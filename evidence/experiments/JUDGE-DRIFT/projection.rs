// Markers receive the complete post-detection tails of the pinned functions.
use intentower_cli::{
    gate::{
        inventory::{Inventory, Issue, MISSING_PO},
        policy::{self, judge, Decision, Outcome, Verdict},
    },
    verify::Status,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::Path};

fn stage_a(mut outcomes: Vec<Outcome>, changed: Vec<String>, build: bool, inv: Inventory) -> Decision {
    let raw_outcomes = outcomes.clone();
    let inputs = Vec::new();
    // Gate's run_with fixes retain to false; the path is only read by verify's retain branch.
    let retain = false;
    let root = Path::new(".");
    // DRIFT A
}

fn stage_b(mut decision: Decision, changed: Vec<String>) -> Decision {
    // DRIFT B
}

fn inventory(complete: bool) -> Inventory {
    let issues = if complete { vec![] } else {
        vec![Issue { code: MISSING_PO, message: "fixture".into(), obligation_id: None }]
    };
    Inventory { dir: ".".into(), obligations: vec![], unloaded_obligations: vec![],
                per_file: vec![], issues }
}

fn inputs(status: Option<Status>) -> Vec<Outcome> {
    status.into_iter().map(|status| Outcome {
        id: "m::inv/INV".into(), kind: "INV".into(), status,
        detail: None, elapsed_ms: 0, smt_checked: false,
    }).collect()
}

fn issues(detected: bool) -> Vec<String> {
    if detected { vec!["lost evidence".into()] } else { Vec::new() }
}

fn observe(stage: &str, detected: bool) -> Value {
    use Status::*;
    let statuses = [SmtDischarged, NotDischarged, Unknown, Timeout, Unsupported, ToolError, Stale, Missing];
    let mut rows = BTreeMap::new();
    let mut all_incoming = true;
    let mut all_rejudged = true;
    let mut observations = 0;
    for status in std::iter::once(None).chain(statuses.map(Some)) {
        for build in [false, true] {
            for complete in [false, true] {
                // At B vary the incoming verdict independently of the current rows.
                let incoming: &[Option<Verdict>] = if stage == "A" { &[None] } else {
                    &[Some(Verdict::Pass), Some(Verdict::Fail), Some(Verdict::Incomplete)]
                };
                for &old in incoming {
                    let out = match old {
                        None => stage_a(inputs(status), issues(detected), build, inventory(complete)),
                        Some(v) => {
                            let mut d = judge(build, complete, inputs(status));
                            d.verdict = v;
                            d.inventory_issues = inventory(complete).issues;
                            stage_b(d, issues(detected))
                        }
                    };
                    assert_eq!(out.raw_outcomes.iter().map(|r| r.status).collect::<Vec<_>>(),
                               status.into_iter().collect::<Vec<_>>());
                    assert_eq!(out.outcomes.len(), usize::from(status.is_some()));
                    assert_eq!(out.build_ok, build);
                    assert_eq!(out.inventory_issues.is_empty(), complete);
                    if let Some(s) = status {
                        let new = format!("{:?}", out.outcomes[0].status);
                        if let Some(previous) = rows.insert(format!("{s:?}"), new.clone()) {
                            assert_eq!(previous, new);
                        }
                    }
                    let recomputed = judge(build, complete, out.outcomes).verdict;
                    all_rejudged &= out.verdict == recomputed;
                    all_incoming &= old == Some(out.verdict);
                    observations += 1;
                }
            }
        }
    }
    let returns = match (all_incoming, all_rejudged) {
        (true, false) => "incoming",
        (false, true) => "rejudged",
        _ => panic!("unresolved return relation for {stage}, detected={detected}"),
    };
    json!({"rows":rows, "returns":returns, "probes":observations})
}

fn main() {
    let mut result = BTreeMap::new();
    for stage in ["A", "B"] {
        result.insert(stage, json!({"clear":observe(stage,false), "detected":observe(stage,true)}));
    }
    println!("{}", json!(result));
}
