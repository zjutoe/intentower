//! Regression for REVIEW-P1: model labels must not change a solver query.
//! Every case runs the CLI, Rossi's POG, and the real cvc5 in a scratch tree.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_intentower");
const INJECTED_LABEL: &str = r#"inv1")(assert(not|true|));"#;

fn scratch() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "intentower-smt-labels-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    dir
}

fn verify(root: &Path, case: &str, label: &str, initial: i32) -> (i32, Value) {
    let model_dir = root.join(case);
    std::fs::create_dir(&model_dir).unwrap();
    std::fs::write(
        model_dir.join("m.eventb"),
        format!(
            "MACHINE m\nVARIABLES\n    x\nINVARIANTS\n    @{label} x >= 0\n\
             EVENTS\n    EVENT INITIALISATION\n    THEN\n        @act1 x := {initial}\n    END\nEND\n"
        ),
    )
    .unwrap();
    std::fs::write(
        model_dir.join("models.json"),
        r#"{"MODEL-001":["m.eventb"]}"#,
    )
    .unwrap();

    let out = model_dir.join("out");
    let run = Command::new("timeout")
        .args(["--kill-after=2s", "30s", BIN, "verify"])
        .arg(&model_dir)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("the CLI, Rossi, and cvc5 must run");
    let code = run.status.code().expect("CLI must exit normally");
    let report: Value = if label == INJECTED_LABEL {
        // The solver must still see the real goal. Schema 1.0 cannot publish
        // this label, so inspect the rejected original result, never rename it.
        assert_eq!(code, 2, "{case}: {run:?}");
        assert!(!out.join("report.json").exists());
        let failure: Value =
            serde_json::from_slice(&std::fs::read(out.join("report.json.error.json")).unwrap())
                .unwrap();
        assert_eq!(failure["artifact_type"], "report_format_failure");
        assert!(failure["validation_error"].as_str().unwrap().contains("id"));
        failure["rejected_report"].clone()
    } else {
        assert!(matches!(code, 0 | 1), "{case}: {run:?}");
        serde_json::from_slice(&std::fs::read(out.join("report.json")).unwrap()).unwrap()
    };
    assert_eq!(
        report["build_ok"], true,
        "{case}: Rossi must accept the model"
    );
    assert_eq!(
        report["po_total"], 1,
        "{case}: no obligation may be dropped"
    );
    assert_eq!(report["obligations"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["obligations"][0]["id"],
        format!("m::INITIALISATION/{label}/INV"),
        "{case}: the original label must remain traceable in the report"
    );
    (code, report)
}

#[test]
fn labels_cannot_turn_a_broken_initialisation_into_a_proof() {
    let root = scratch();
    for (case, label, initial, expected_exit, expected_status) in [
        ("broken", "inv1", -1, 1, "NOT_DISCHARGED"),
        ("broken-injected", INJECTED_LABEL, -1, 2, "NOT_DISCHARGED"),
        ("valid", "inv1", 0, 0, "SMT_DISCHARGED"),
        ("valid-injected", INJECTED_LABEL, 0, 2, "SMT_DISCHARGED"),
    ] {
        let (code, report) = verify(&root, case, label, initial);
        assert_eq!(code, expected_exit, "{case}: {report}");
        assert_eq!(
            report["obligations"][0]["status"], expected_status,
            "{case}"
        );
        assert_eq!(
            report["verification"]["status"],
            if initial == 0 {
                "ALL_DISCHARGED"
            } else {
                "CANDIDATE_COUNTEREXAMPLE"
            },
            "{case}"
        );
    }
}
