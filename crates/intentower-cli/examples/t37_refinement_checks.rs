//! T37 only: real typed-sequent premises and concrete refinement witnesses.
//! SAT queries are separate evidence, never model proof discharges.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use intentower_cli::po::{self, Kind, Po};
use intentower_cli::smt::encode;
use intentower_cli::solver::{Outcome, cvc5::Cvc5};

const CLASSES: [&str; 8] = [
    "smt_discharged",
    "not_discharged",
    "unknown",
    "timeout",
    "unsupported",
    "tool_error",
    "stale",
    "missing",
];
const ABSTRACT_FLAGS: [&str; 6] = [
    "baseline_ok",
    "policy_pinned",
    "versions_match",
    "evidence_fresh",
    "build_ok",
    "inventory_complete",
];
const CONCRETE_FLAGS: [&str; 6] = [
    "baseline_flag",
    "policy_flag",
    "versions_flag",
    "fresh_flag",
    "build_flag",
    "inventory_flag",
];
const NEXT_FLAGS: [&str; 6] = [
    "next_baseline",
    "next_policy",
    "next_versions",
    "next_fresh",
    "next_build",
    "next_inventory",
];

fn equalities(query: &mut Po, values: Vec<(String, i64)>) -> Result<(), String> {
    for (name, value) in values {
        let predicate = rossi::parser::parse_predicate_str(&format!("{name} = {value}"))
            .map_err(|err| format!("invalid witness AST: {err}"))?;
        query.typed_hypotheses.push(predicate);
    }
    Ok(())
}

fn state_bindings(counts: [i64; 8], flags: [i64; 6], verdict: i64) -> Vec<(String, i64)> {
    let mut values = vec![
        ("required_count".into(), counts.iter().sum()),
        ("discharged_count".into(), counts[0]),
        ("counterexample".into(), i64::from(counts[1] > 0)),
        ("verdict".into(), verdict),
        ("decision".into(), verdict),
    ];
    for (class, count) in CLASSES.iter().zip(counts) {
        values.push((format!("{class}_count"), count));
    }
    for ((abstract_name, concrete_name), flag) in
        ABSTRACT_FLAGS.iter().zip(CONCRETE_FLAGS).zip(flags)
    {
        values.push((abstract_name.to_string(), flag));
        values.push((concrete_name.to_string(), flag));
    }
    values
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: t37_refinement_checks <real-project> <new-output-directory>".into());
    }
    let obligations = po::load_project(&PathBuf::from(&args[0]))?;
    let ids: BTreeSet<_> = obligations.iter().map(Po::full_id).collect();
    if ids.len() != obligations.len() || obligations.is_empty() {
        return Err("empty or duplicate real PO inventory".into());
    }
    if !obligations.iter().any(|p| p.machine == "m0")
        || !obligations
            .iter()
            .any(|p| p.machine == "m1" && matches!(p.kind, Kind::Grd | Kind::Sim))
    {
        return Err("missing M0 or real M1 refinement obligations".into());
    }
    let output = PathBuf::from(&args[1]);
    std::fs::create_dir(&output)?;
    let solver = Cvc5 {
        bin: PathBuf::from("cvc5"),
        timeout: Duration::from_secs(5),
    };
    let false_ast =
        rossi::parser::parse_predicate_str("⊥").map_err(|err| format!("false AST: {err}"))?;
    let mut checks = Vec::new();
    let mut all_sat = true;
    let mut by_machine_kind = BTreeMap::new();
    for (index, original) in obligations.iter().enumerate() {
        *by_machine_kind
            .entry(format!("{}/{}", original.machine, original.kind.as_str()))
            .or_insert(0usize) += 1;
        let mut query = original.clone();
        query.typed_goal = false_ast.clone();
        let script = encode::encode(&query).map_err(|err| err.to_string())?;
        let name = format!("P5-T37-premise-{:04}.smt2", index + 1);
        std::fs::write(output.join(&name), &script)?;
        let outcome = solver.check_sat("T37-premises", &script);
        all_sat &= outcome == Outcome::Sat;
        checks.push(serde_json::json!({
            "original_po_id": original.full_id(), "kind": original.kind.as_str(),
            "hypotheses": original.hypothesis_texts(), "original_goal": original.goal_text(),
            "script": name, "solver_outcome": format!("{outcome:?}"),
            "query_kind": "premise_consistency_not_proof_discharge",
        }));
    }
    let mut cases = Vec::new();
    for (index, class) in CLASSES.iter().enumerate() {
        let mut counts = [0; 8];
        counts[index] = 1;
        let event = if index == 0 {
            "assess_pass"
        } else if index == 1 {
            "assess_fail"
        } else {
            "assess_incomplete"
        };
        cases.push((format!("single-{class}"), event, counts, [1; 6]));
    }
    cases.push((
        "zero-obligations".into(),
        "assess_incomplete",
        [0; 8],
        [1; 6],
    ));
    for index in 2..8 {
        let mut counts = [0; 8];
        counts[1] = 1;
        counts[index] = 1;
        cases.push((
            format!("counterexample-plus-{}", CLASSES[index]),
            "assess_fail",
            counts,
            [1; 6],
        ));
    }
    for index in 0..4 {
        let mut flags = [1; 6];
        flags[index] = 0;
        cases.push((
            format!("invalid-{}-with-counterexample", CONCRETE_FLAGS[index]),
            "assess_incomplete",
            [0, 1, 1, 0, 0, 0, 0, 0],
            flags,
        ));
    }
    for index in 4..6 {
        let mut flags = [1; 6];
        flags[index] = 0;
        cases.push((
            format!("bad-{}-all-discharged", CONCRETE_FLAGS[index]),
            "assess_incomplete",
            [1, 0, 0, 0, 0, 0, 0, 0],
            flags,
        ));
        cases.push((
            format!("bad-{}-with-counterexample", CONCRETE_FLAGS[index]),
            "assess_fail",
            [0, 1, 1, 0, 0, 0, 0, 0],
            flags,
        ));
    }
    cases.push((
        "all-six-unresolved".into(),
        "assess_incomplete",
        [0, 0, 1, 1, 1, 1, 1, 1],
        [1; 6],
    ));
    cases.push((
        "discharged-and-six-unresolved".into(),
        "assess_incomplete",
        [2, 0, 1, 1, 1, 1, 1, 1],
        [1; 6],
    ));
    cases.push((
        "counterexample-and-all-others".into(),
        "assess_fail",
        [2, 1, 1, 1, 1, 1, 1, 1],
        [1; 6],
    ));
    let mut witnesses = Vec::new();
    for (name, event, counts, flags) in cases {
        let id = format!("{event}/glue_verdict/INV");
        let original = obligations
            .iter()
            .find(|p| p.machine == "m1" && p.id == id)
            .ok_or_else(|| format!("missing real witness sequent: m1::{id}"))?;
        let mut query = original.clone();
        query.typed_goal = false_ast.clone();
        let mut bindings = state_bindings([0; 8], [0; 6], 2);
        bindings.extend([
            ("next_required".into(), counts.iter().sum()),
            ("next_discharged".into(), counts[0]),
            ("next_counterexample".into(), i64::from(counts[1] > 0)),
        ]);
        for (class, count) in CLASSES.iter().zip(counts) {
            bindings.push((format!("next_{class}"), count));
        }
        for (variable, flag) in NEXT_FLAGS.iter().zip(flags) {
            bindings.push((variable.to_string(), flag));
        }
        equalities(&mut query, bindings)?;
        let script = encode::encode(&query).map_err(|err| err.to_string())?;
        let file = format!("P5-T37-witness-{name}.smt2");
        std::fs::write(output.join(&file), &script)?;
        let outcome = solver.check_sat("T37-witness", &script);
        all_sat &= outcome == Outcome::Sat;
        witnesses.push(serde_json::json!({
            "name": name, "event": event, "original_po_id": original.full_id(),
            "before_state": "concrete and abstract INITIALISATION values",
            "next_counts": counts, "next_flags": flags, "script": file,
            "solver_outcome": format!("{outcome:?}"),
        }));
    }
    let original = obligations
        .iter()
        .find(|p| p.machine == "m1" && p.id == "invalidate/glue_verdict/INV")
        .ok_or("missing real invalidate sequent")?;
    let mut query = original.clone();
    query.typed_goal = false_ast.clone();
    equalities(
        &mut query,
        state_bindings([1, 0, 0, 0, 0, 0, 0, 0], [1; 6], 0),
    )?;
    let script = encode::encode(&query).map_err(|err| err.to_string())?;
    std::fs::write(output.join("P5-T37-witness-invalidate-pass.smt2"), &script)?;
    let outcome = solver.check_sat("T37-invalidate", &script);
    all_sat &= outcome == Outcome::Sat;
    witnesses.push(serde_json::json!({
        "name": "invalidate-pass", "original_po_id": original.full_id(),
        "script": "P5-T37-witness-invalidate-pass.smt2", "solver_outcome": format!("{outcome:?}"),
    }));
    let mut control = obligations[0].clone();
    control.typed_hypotheses.push(false_ast.clone());
    control.typed_goal = false_ast;
    let script = encode::encode(&control).map_err(|err| err.to_string())?;
    std::fs::write(output.join("P5-T37-premise-contradiction.smt2"), &script)?;
    let control_outcome = solver.check_sat("T37-contradiction", &script);
    let success = all_sat && control_outcome == Outcome::Unsat;
    let report = serde_json::json!({
        "query_kind": "premise_consistency_and_witnesses_not_proof_discharge",
        "original_po_count": obligations.len(), "by_machine_kind": by_machine_kind,
        "checks": checks, "class_order": CLASSES, "witnesses": witnesses,
        "contradiction_control": format!("{control_outcome:?}"),
        "all_premises_and_witnesses_sat_control_unsat": success,
        "scope": "Only real sequents and specified witnesses; not implementation proof",
    });
    std::fs::write(
        output.join("P5-T37-refinement-checks.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    if !success {
        return Err("SAT/UNSAT control failed; inspect evidence".into());
    }
    println!(
        "HYPOTHESES SAT: {}; witnesses SAT: {}; contradiction UNSAT",
        obligations.len(),
        report["witnesses"].as_array().unwrap().len()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("T37 refinement check failed: {error}");
        std::process::exit(2);
    }
}
