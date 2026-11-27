// The generator inserts verbatim, hash-checked production source at each marker.
use intentower_cli::{
    gate::{
        inventory::Inventory,
        policy::{self, judge, Decision, Outcome, Verdict},
        provenance::{self, Input},
    },
    verify::Status,
};
use std::{collections::BTreeSet, fs, path::Path};

mod a {
    use super::*;
    // SOURCE A_READ
    // SOURCE A_ARTIFACTS
    // SOURCE A_COLLECT

    pub fn observe(root: &Path, inputs: Vec<Input>) -> (usize, usize, Decision) {
        let dir = root.join("po");
        let build = true;
        let retain = false; // Gate's production run_with entry.
        let inv = Inventory {
            dir: dir.clone(), obligations: vec![], unloaded_obligations: vec![],
            per_file: vec![], issues: vec![],
        };
        let mut outcomes = vec![Outcome {
            id: "m::inv/INV".into(), kind: "INV".into(), status: Status::SmtDischarged,
            elapsed_ms: 0, smt_checked: true, detail: None,
        }];
        let raw_outcomes = outcomes.clone();
        // SOURCE A_CALL
        let local = changed.len();
        // SOURCE A_ENUMERATE
        let total = changed.len();
        let decision = {
            // SOURCE A_RETURN
        };
        (local, total, decision)
    }
}

mod b {
    use super::*;
    // SOURCE B_READ

    pub fn observe(mut decision: Decision, mut changed: Vec<String>) -> (usize, Decision) {
        // The caller supplies the state immediately before the finish loop.
        // SOURCE B_LOOP
        let total = changed.len();
        let decision = (|| {
            // SOURCE B_RETURN
        })();
        (total, decision)
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let root_arg = args.next().unwrap();
    let root = Path::new(&root_arg);
    let baseline_issue: bool = args.next().unwrap().parse().unwrap();
    let between = args.next().unwrap();
    let inputs: Vec<Input> = args.enumerate().map(|(i, sha256)| Input {
        path: root.join(format!("slot-{i}")).to_str().unwrap().to_owned(),
        role: provenance::MODEL_SOURCE,
        sha256,
    }).collect();
    let (a_local, a_total, decision) = a::observe(root, inputs);
    let a_verdict = format!("{:?}", decision.verdict);
    match between.as_str() {
        "restore-first" => { fs::copy(root.join("original-first"), &decision.inputs[0].path).unwrap(); }
        "delete-last" => fs::remove_file(&decision.inputs.last().unwrap().path).unwrap(),
        "keep" => {}
        _ => panic!("unknown between-stage action"),
    }
    let seed = if baseline_issue { vec!["prior baseline issue".into()] } else { vec![] };
    let (b_total, final_decision) = b::observe(decision, seed);
    println!("{}", serde_json::json!({
        "A_local": a_local, "A_total": a_total, "A_verdict": a_verdict,
        "B_total": b_total, "final": format!("{:?}", final_decision.verdict),
    }));
}
