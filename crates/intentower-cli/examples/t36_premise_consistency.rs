//! T36 only: check the complete premises of real typed Rossi sequents.
//! These SAT queries are not proof discharges and never change PO reports.
use std::path::PathBuf;
use std::time::Duration;

use intentower_cli::po;
use intentower_cli::smt::encode;
use intentower_cli::solver::{Outcome, cvc5::Cvc5};

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: t36_premise_consistency <rossi-project> <new-output-directory>".into());
    }
    let obligations = po::load_project(&PathBuf::from(&args[0]))?;
    if obligations.is_empty() {
        return Err("zero real proof obligations; no consistency claim".into());
    }
    let output = PathBuf::from(&args[1]);
    std::fs::create_dir(&output)?;
    let solver = Cvc5 {
        bin: PathBuf::from("cvc5"),
        timeout: Duration::from_secs(5),
    };
    let false_ast = rossi::parser::parse_predicate_str("⊥")
        .map_err(|err| format!("cannot construct false AST: {err}"))?;
    let mut checks = Vec::new();
    let mut all_sat = true;
    for (index, original) in obligations.iter().enumerate() {
        // Preserve every typed hypothesis and the type environment. The existing
        // encoder emits H AND NOT(false), so this asks whether H is satisfiable.
        let mut query = original.clone();
        query.typed_goal = false_ast.clone();
        let script = encode::encode(&query).map_err(|err| err.to_string())?;
        let name = format!("P5-T36-premise-{:04}.smt2", index + 1);
        std::fs::write(output.join(&name), &script)?;
        let outcome = solver.check_sat("T36-premises", &script);
        all_sat &= outcome == Outcome::Sat;
        checks.push(serde_json::json!({
            "original_po_id": original.full_id(),
            "query_kind": "premise_consistency_not_proof_discharge",
            "hypotheses": original.hypothesis_texts(),
            "original_goal": original.goal_text(),
            "script": name,
            "solver_outcome": format!("{outcome:?}"),
        }));
    }
    // Real event premises, with concrete before-state and input witnesses.
    // Extra equalities are parsed as ASTs and use the original solved types.
    let state_names = [
        "required_count",
        "discharged_count",
        "counterexample",
        "baseline_ok",
        "policy_pinned",
        "versions_match",
        "evidence_fresh",
        "build_ok",
        "inventory_complete",
        "verdict",
    ];
    let next_names = [
        "next_required",
        "next_discharged",
        "next_counterexample",
        "next_baseline",
        "next_policy",
        "next_versions",
        "next_fresh",
        "next_build",
        "next_inventory",
    ];
    let cases = [
        ("valid-pass", "assess_pass", [1, 1, 0, 1, 1, 1, 1, 1, 1]),
        ("counterexample", "assess_fail", [2, 0, 1, 1, 1, 1, 1, 1, 1]),
        (
            "counterexample-incomplete-inventory",
            "assess_fail",
            [2, 0, 1, 1, 1, 1, 1, 1, 0],
        ),
        (
            "unresolved",
            "assess_incomplete",
            [1, 0, 0, 1, 1, 1, 1, 1, 1],
        ),
        (
            "zero-required",
            "assess_incomplete",
            [0, 0, 0, 1, 1, 1, 1, 1, 1],
        ),
        (
            "bad-baseline",
            "assess_incomplete",
            [1, 1, 0, 0, 1, 1, 1, 1, 1],
        ),
        (
            "unpinned-policy",
            "assess_incomplete",
            [1, 1, 0, 1, 0, 1, 1, 1, 1],
        ),
        (
            "wrong-version",
            "assess_incomplete",
            [1, 1, 0, 1, 1, 0, 1, 1, 1],
        ),
        (
            "stale-counterexample",
            "assess_incomplete",
            [1, 0, 1, 1, 1, 1, 0, 1, 1],
        ),
        (
            "build-failure",
            "assess_incomplete",
            [1, 1, 0, 1, 1, 1, 1, 0, 1],
        ),
        (
            "incomplete-inventory",
            "assess_incomplete",
            [1, 1, 0, 1, 1, 1, 1, 1, 0],
        ),
    ];
    let mut witnesses = Vec::new();
    for (name, event, values) in cases {
        let id = format!("{event}/pass_nonempty/INV");
        let original = obligations
            .iter()
            .find(|po| po.id == id)
            .ok_or_else(|| format!("missing real witness sequent: {id}"))?;
        let mut query = original.clone();
        query.typed_goal = false_ast.clone();
        for (variable, value) in state_names
            .iter()
            .zip([0, 0, 0, 0, 0, 0, 0, 0, 0, 2])
            .chain(next_names.iter().zip(values))
        {
            query.typed_hypotheses.push(
                rossi::parser::parse_predicate_str(&format!("{variable} = {value}"))
                    .map_err(|err| format!("invalid witness AST: {err}"))?,
            );
        }
        let script = encode::encode(&query).map_err(|err| err.to_string())?;
        let file = format!("P5-T36-witness-{name}.smt2");
        std::fs::write(output.join(&file), &script)?;
        let outcome = solver.check_sat("T36-witness", &script);
        all_sat &= outcome == Outcome::Sat;
        witnesses.push(serde_json::json!({
            "name": name, "original_po_id": original.full_id(),
            "before_state": "INITIALISATION values", "next_values": values,
            "script": file, "solver_outcome": format!("{outcome:?}"),
        }));
    }
    let original = obligations
        .iter()
        .find(|po| po.id == "invalidate/pass_nonempty/INV")
        .ok_or("missing real invalidate witness sequent")?;
    let mut query = original.clone();
    query.typed_goal = false_ast.clone();
    for (variable, value) in state_names.iter().zip([1, 1, 0, 1, 1, 1, 1, 1, 1, 0]) {
        query.typed_hypotheses.push(
            rossi::parser::parse_predicate_str(&format!("{variable} = {value}"))
                .map_err(|err| format!("invalid pass-state AST: {err}"))?,
        );
    }
    let script = encode::encode(&query).map_err(|err| err.to_string())?;
    std::fs::write(output.join("P5-T36-witness-invalidate-pass.smt2"), &script)?;
    let outcome = solver.check_sat("T36-invalidate-witness", &script);
    all_sat &= outcome == Outcome::Sat;
    witnesses.push(serde_json::json!({
        "name": "invalidate-pass", "original_po_id": original.full_id(),
        "script": "P5-T36-witness-invalidate-pass.smt2",
        "solver_outcome": format!("{outcome:?}"),
    }));
    // An explicit contradiction must be rejected by the same typed pipeline.
    let mut control = obligations[0].clone();
    control.typed_hypotheses.push(false_ast.clone());
    control.typed_goal = false_ast;
    let script = encode::encode(&control).map_err(|err| err.to_string())?;
    std::fs::write(output.join("P5-T36-premise-contradiction.smt2"), &script)?;
    let control_outcome = solver.check_sat("T36-contradiction", &script);
    let success = all_sat && control_outcome == Outcome::Unsat;
    let report = serde_json::json!({
        "query_kind": "premise_consistency_not_proof_discharge",
        "original_po_count": obligations.len(),
        "checks": checks,
        "witnesses": witnesses,
        "contradiction_control": format!("{control_outcome:?}"),
        "all_premises_sat_and_control_unsat": success,
        "scope": "Only these real sequents; not general soundness or source-code proof",
    });
    std::fs::write(
        output.join("P5-T36-premise-consistency.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    if !success {
        return Err("premise SAT or contradiction-control check failed; inspect report".into());
    }
    println!(
        "HYPOTHESES SAT: {}/{}; contradiction UNSAT",
        obligations.len(),
        obligations.len()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("T36 premise check failed: {error}");
        std::process::exit(2);
    }
}
