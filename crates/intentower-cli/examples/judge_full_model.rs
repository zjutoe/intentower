//! SPEC-004 §2–3: the three assessment events of MODEL-008 under the input map.
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;

use intentower_cli::gate::provenance::sha256;
use intentower_cli::po::Sort;
use intentower_cli::smt::{arithmetic, logic, smt_name};
use intentower_cli::solver::{Outcome, cvc5::Cvc5};
use rossi::ast::{Component, Event};
use rossi::formula::{AssignmentKind, ExpressionKind, Type, TypeEnvironmentBuilder};
use serde_json::json;

const COUNTS: [&str; 8] = [
    "smt_discharged",
    "not_discharged",
    "unknown",
    "timeout",
    "unsupported",
    "tool_error",
    "stale",
    "missing",
];

/// Independent SPEC input map. Eight unconstrained natural counts and two Booleans.
fn input_domain() -> Result<(BTreeMap<String, Sort>, String), Box<dyn Error>> {
    let mut script =
        "(set-logic QF_LIA)\n(declare-const build Bool)\n(declare-const inventory Bool)\n"
            .to_string();
    let mut sorts = BTreeMap::new();
    let mut buckets = Vec::new();
    for status in COUNTS {
        let name = format!("next_{status}");
        let symbol = smt_name(&name).map_err(|e| e.to_string())?;
        script.push_str(&format!(
            "(declare-const {symbol} Int)\n(assert (>= {symbol} 0))\n"
        ));
        buckets.push(symbol);
        sorts.insert(name, Sort::Int);
    }
    let sum = format!("(+ {})", buckets.join(" "));
    for (name, value) in [
        ("required", sum.as_str()),
        ("discharged", &buckets[0]),
        (
            "counterexample",
            "(ite (> intentower_next_not_discharged 0) 1 0)",
        ),
        ("baseline", "1"),
        ("policy", "1"),
        ("versions", "1"),
        ("fresh", "1"),
        ("build", "(ite build 1 0)"),
        ("inventory", "(ite inventory 1 0)"),
    ] {
        let parameter = format!("next_{name}");
        script.push_str(&format!(
            "(define-fun {} () Int {value})\n",
            smt_name(&parameter).map_err(|e| e.to_string())?
        ));
        sorts.insert(parameter, Sort::Int);
    }
    Ok((sorts, script))
}

fn event_terms(
    event: &Event,
    sorts: &BTreeMap<String, Sort>,
    variables: &[String],
) -> Result<(String, String), Box<dyn Error>> {
    let names: BTreeSet<_> = event.parameters.iter().map(|p| p.name.clone()).collect();
    if event.extended
        || !event.with.is_empty()
        || !event.witnesses.is_empty()
        || names.len() != event.parameters.len()
        || names != sorts.keys().cloned().collect()
    {
        return Err(format!("unsupported refinement or parameters: {}", event.name).into());
    }
    let mut env = TypeEnvironmentBuilder::new();
    for name in names {
        env.insert(name, Type::Int);
    }
    let params = env.make_snapshot();
    let mut guards = Vec::new();
    for guard in &event.guards {
        if guard.is_theorem {
            return Err("unexpected theorem guard".into());
        }
        let checked = guard.predicate.type_check(&params);
        let pred = checked
            .typed
            .ok_or_else(|| format!("guard type error: {:?}", checked.problems))?;
        guards.push(logic::predicate(&pred, sorts).map_err(|e| e.to_string())?);
    }
    for name in variables {
        env.insert(name.clone(), Type::Int);
    }
    let actions_env = env.into_snapshot();
    let mut assigned = BTreeMap::new();
    for action in &event.actions {
        let checked = action
            .action
            .assignment()
            .ok_or("unexpected skip")?
            .type_check(&actions_env);
        let assignment = checked
            .typed
            .ok_or_else(|| format!("action type error: {:?}", checked.problems))?;
        let AssignmentKind::BecomesEqualTo { idents, values } = assignment.kind() else {
            return Err("unsupported nondeterministic action".into());
        };
        for (ident, rhs) in idents.iter().zip(values) {
            let ExpressionKind::FreeIdentifier(name) = ident.kind() else {
                return Err("non-identifier target".into());
            };
            // The supported integer expression fragment is total. Reject unknown
            // names or constructs even in actions assigning other state fields.
            let term = arithmetic::expression(rhs, sorts).map_err(|e| e.to_string())?;
            if assigned.insert(name.clone(), term).is_some() {
                return Err("duplicate assignment".into());
            }
        }
    }
    if assigned.keys().cloned().collect::<BTreeSet<_>>() != variables.iter().cloned().collect() {
        return Err("assessment does not assign the model state exactly once".into());
    }
    let decision = assigned
        .remove("decision")
        .ok_or("missing decision assignment")?;
    Ok((format!("(and true {})", guards.join(" ")), decision))
}

fn main() -> Result<(), Box<dyn Error>> {
    let manifest = fs::read("models/gate/models.json")?;
    let mapping: serde_json::Value = serde_json::from_slice(&manifest)?;
    if mapping["MODEL-008"] != json!(["m0.eventb", "m1.eventb"]) {
        return Err("changed MODEL-008 mapping".into());
    }
    let m0 = fs::read("models/gate/m0.eventb")?;
    let m1 = fs::read_to_string("models/gate/m1.eventb")?;
    let components = rossi::parser::parse_components(&m1)?;
    let [Component::Machine(machine)] = components.as_slice() else {
        return Err("expected one machine".into());
    };
    if machine.name != "m1" || machine.refines.as_deref() != Some("m0") || !machine.sees.is_empty()
    {
        return Err("unexpected machine context".into());
    }
    let variables = machine
        .variables
        .iter()
        .map(|v| v.name.clone())
        .collect::<Vec<_>>();
    let (sorts, mut script) = input_domain()?;
    let events = ["assess_pass", "assess_fail", "assess_incomplete"];
    let mut event_names = vec!["invalidate"];
    event_names.extend(events);
    let actual: BTreeSet<_> = machine.events.iter().map(|e| e.name.as_str()).collect();
    if actual != event_names.into_iter().collect() || actual.len() != machine.events.len() {
        return Err("unexpected event inventory".into());
    }
    for name in events {
        let event = machine.events.iter().find(|e| e.name == name).unwrap();
        let (guard, decision) = event_terms(event, &sorts, &variables)?;
        script.push_str(&format!(
            "(define-fun {name} () Bool {guard})\n(define-fun {name}_decision () Int {decision})\n"
        ));
    }
    // The oracle uses the aggregate equality promised by SPEC-004, independent
    // of the case syntax in the source guards.
    script += "(define-fun spec_pass () Bool (and build inventory (> intentower_next_required 0) (= intentower_next_discharged intentower_next_required)))\n";
    script += "(define-fun spec_fail () Bool (> intentower_next_not_discharged 0))\n";
    script += "(define-fun spec_incomplete () Bool (not (or spec_pass spec_fail)))\n";
    let solver = Cvc5::from_env();
    let mut checks = Vec::new();
    let mut success = true;
    let mut check = |id: &str, assertion: String, expected| {
        let query = format!("{script}(assert {assertion})\n(check-sat)\n");
        let observed = solver.check_sat(id, &query);
        success &= observed == expected;
        checks.push(
            json!({"id":id,"assertion":assertion,"query_sha256":sha256(query.as_bytes()),
                           "expected":format!("{expected:?}"),"result":format!("{observed:?}")}),
        );
    };
    check(
        "partition",
        "(not (= (+ (ite assess_pass 1 0) (ite assess_fail 1 0) (ite assess_incomplete 1 0)) 1))"
            .into(),
        Outcome::Unsat,
    );
    for (code, case) in ["pass", "fail", "incomplete"].iter().enumerate() {
        let event = format!("assess_{case}");
        check(
            &format!("{case}-equivalence"),
            format!("(not (= {event} spec_{case}))"),
            Outcome::Unsat,
        );
        check(
            &format!("{case}-decision"),
            format!("(and {event} (distinct {event}_decision {code}))"),
            Outcome::Unsat,
        );
        check(&format!("{case}-reachable"), event, Outcome::Sat);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "command": "cargo run --locked --offline -p intentower-cli --example judge_full_model",
            "model": "models/gate/models.json#MODEL-008",
            "source_sha256":{"models/gate/models.json":sha256(&manifest),"models/gate/m0.eventb":sha256(&m0),"models/gate/m1.eventb":sha256(m1.as_bytes())},
            "logic":"QF_LIA","query_construction":"common_smt2 followed by (assert <assertion>) and (check-sat), each with LF",
            "common_smt2":script,"checks":checks,"success":success
        }))?
    );
    if !success {
        return Err("model correspondence query did not have the expected result".into());
    }
    Ok(())
}
