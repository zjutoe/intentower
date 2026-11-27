// Template for rust_projection.py. JUDGE markers receive verbatim Rust statements.
use intentower_cli::{gate::policy::{judge, Outcome, Verdict}, verify::Status};
use serde_json::json;
use std::collections::BTreeMap;

fn outcome(status: Status) -> Outcome {
    Outcome { id: "a".into(), kind: "INV".into(), status, elapsed_ms: 0,
              detail: None, smt_checked: false }
}

fn observations(outcomes: Vec<Outcome>) -> (BTreeMap<&'static str, usize>, bool, bool) {
    // JUDGE COUNT
    // JUDGE NAMED
    // JUDGE COUNTEREXAMPLES
    // JUDGE ALL
    (counts, !counterexamples.is_empty(), all_discharged)
}

fn branch(build_ok: bool, inventory_complete: bool, outcomes: Vec<Outcome>,
          counterexamples: Vec<String>, all_discharged: bool) -> Verdict {
    // JUDGE VERDICT
    verdict
}

fn main() {
    use Status::*;
    let mut statuses = Vec::new();
    for status in [SmtDischarged, NotDischarged, Unknown, Timeout,
                   Unsupported, ToolError, Stale, Missing] {
        let rows = vec![outcome(status)];
        let (counts, has_counterexample, all_discharged) = observations(rows.clone());
        let ids = if has_counterexample { vec!["a".into()] } else { vec![] };
        let projected = branch(true, true, rows.clone(), ids, all_discharged);
        let decision = judge(true, true, rows);
        assert_eq!(decision.counts, counts);
        assert_eq!(decision.verdict, projected);
        assert_eq!(counts.len(), 1);
        let (count_key, count) = counts.first_key_value().unwrap();
        assert_eq!(*count, 1);
        statuses.push(json!({"variant": format!("{status:?}"), "status_key": status.as_str(),
            "count_key": count_key, "has_counterexample": has_counterexample,
            "all_discharged": all_discharged}));
    }
    let (empty_counts, empty_counterexample, empty_all) = observations(vec![]);
    assert_eq!(empty_counts, judge(true, true, vec![]).counts);
    let mut branches = Vec::new();
    for mask in 0..32u8 {
        let [has_counterexample, build_ok, inventory_complete, empty, all_discharged] =
            [1, 2, 4, 8, 16].map(|bit| mask & bit != 0);
        let rows = if empty { vec![] } else { vec![outcome(Unknown)] };
        let ids = if has_counterexample { vec!["a".into()] } else { vec![] };
        let verdict = branch(build_ok, inventory_complete, rows, ids, all_discharged);
        let verdict_name = match verdict {
            Verdict::Pass => "PASS",
            Verdict::Fail => "FAIL",
            Verdict::Incomplete => "INCOMPLETE",
        };
        branches.push(json!({"has_counterexample": has_counterexample, "build_ok": build_ok,
            "inventory_complete": inventory_complete, "empty": empty,
            "all_discharged": all_discharged, "verdict": verdict_name}));
    }
    println!("{}", json!({"usize_max": usize::MAX, "statuses": statuses, "branches": branches,
        "empty_observations": {"counts": empty_counts, "has_counterexample": empty_counterexample,
                               "all_discharged": empty_all}}));
}
