//! T38: SPEC-003 boundary contracts against the real CLI and real tools.
//! Wrappers inject only named faults; successful proof decisions use cvc5.
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use intentower_cli::gate::{policy, provenance};
use intentower_cli::report;
use intentower_cli::verify::Status;
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_intentower");
const MODEL: &str = "MACHINE m\nVARIABLES x\nINVARIANTS\n @inv1 x >= 0\nEVENTS\n EVENT INITIALISATION\n THEN\n  @act1 x := 0\n END\nEND\n";
static SERIAL: AtomicU64 = AtomicU64::new(0);
// Separate files keep typed loads unambiguous while final IDs still collide.
const DUPLICATE_EXPORT: &str = "if phase=='run':\n    result=subprocess.run([real,*sys.argv[1:]])\n    if result.returncode: sys.exit(result.returncode)\n    project=pathlib.Path(sys.argv[sys.argv.index('-o')+1])\n    p=next(project.glob('*.bpo'))\n    p.with_name(p.name+'.bpo').write_bytes(p.read_bytes())\n    (root/'current-project').write_text(str(project))\n";

fn real_tool(name: &str) -> String {
    let out = Command::new("which").arg(name).output().unwrap();
    assert!(out.status.success(), "required real tool: {name}");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

struct Fixture {
    root: PathBuf,
    report: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> Self {
        let parent = std::env::var_os("INTENTOWER_T38_ARTIFACTS")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let root = parent.join(format!(
            "P5-T38-{}-{}-{label}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir(&root).unwrap();
        for dir in ["models", "approvals", "bin"] {
            std::fs::create_dir(root.join(dir)).unwrap();
        }
        let this = Self {
            report: root.join("out/report.json"),
            root,
        };
        this.write("models/m.eventb", MODEL);
        this.write(
            "models/models.json",
            json!({"MODEL-001":["m.eventb"]}).to_string(),
        );
        this.write("approved.txt", "frozen test input\n");
        let policy = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../project.json");
        this.write("project.json", std::fs::read(policy).unwrap());
        this.write("approvals/baseline.json", json!({
            "sha256": {"project.json":this.hash("project.json"), "approved.txt":this.hash("approved.txt")},
            "model_ids":{"MODEL-001":["models/m.eventb"]}
        }).to_string());
        for tool in ["rossi", "cvc5"] {
            this.wrapper(tool, "");
        }
        this
    }

    fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        std::fs::write(self.root.join(path), bytes).unwrap();
    }

    fn hash(&self, path: &str) -> String {
        provenance::sha256(&std::fs::read(self.root.join(path)).unwrap())
    }

    fn json(&self, path: &str) -> Value {
        serde_json::from_slice(&std::fs::read(self.root.join(path)).unwrap()).unwrap()
    }

    fn fixture_pin_policy(&self, value: Value) {
        self.write("project.json", value.to_string());
        let mut base = self.json("approvals/baseline.json");
        base["sha256"]["project.json"] = json!(self.hash("project.json"));
        self.write("approvals/baseline.json", base.to_string());
    }

    fn wrapper(&self, tool: &str, fault: &str) {
        let real = real_tool(tool);
        let script = format!(
            "#!/usr/bin/env python3\nimport os,sys,json,pathlib,subprocess,time,copy,xml.etree.ElementTree as ET\n\
             root=pathlib.Path({root})\n\
             phase='version' if '--version' in sys.argv else 'run'\n\
             with (root/'calls.jsonl').open('a') as log: log.write(json.dumps({{'tool':{tool},'phase':phase}})+'\\n')\n\
             real={real}\n{fault}\n\
             os.execv(real,[real,*sys.argv[1:]])\n",
            root = json!(self.root.to_string_lossy()),
            tool = json!(tool),
            real = json!(real),
        );
        let path = self.root.join("bin").join(tool);
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn run(&self, operation: &str, extra: &[&str]) -> Output {
        self.run_bounded(operation, extra, "20s")
    }

    fn run_bounded(&self, operation: &str, extra: &[&str], deadline: &str) -> Output {
        let out = if operation == "verify" {
            self.report.parent().unwrap()
        } else {
            &self.report
        };
        let mut command = Command::new("timeout");
        command.args([deadline, BIN, operation, "models"]);
        if !extra.contains(&"--out") {
            command.arg("--out").arg(out);
        }
        command
            .args(["--timeout-secs", "1"])
            .args(extra)
            .current_dir(&self.root)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    self.root.join("bin").display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .env("INTENTOWER_CVC5", self.root.join("bin/cvc5"))
            .env_remove("INTENTOWER_TIMEOUT_SECS");
        let output = command.output().unwrap();
        let index = SERIAL.fetch_add(1, Ordering::SeqCst);
        self.write(&format!("P5-T38-invocation-{index}.json"), json!({
            "operation":operation,"extra":extra,"exit_code":output.status.code(),
            "stdout":String::from_utf8_lossy(&output.stdout),"stderr":String::from_utf8_lossy(&output.stderr)
        }).to_string());
        assert!(
            !String::from_utf8_lossy(&output.stderr).contains("panicked"),
            "{output:?}"
        );
        output
    }

    fn assert_preflight(&self, output: &Output, artifact: &str) -> Value {
        assert_eq!(
            output.status.code(),
            Some(2),
            "{output:?}; fixture {}",
            self.root.display()
        );
        assert!(
            !self.report.exists(),
            "preflight cannot replace a verification report"
        );
        assert!(!self.root.join("out/pog").exists());
        let value = self.json("out/report.json.error.json");
        assert_eq!(value["artifact_type"], artifact);
        assert_eq!(value["verification_started"], false);
        for key in ["schema_version", "obligations", "po_total", "gate"] {
            assert!(value.get(key).is_none());
        }
        if let Ok(calls) = std::fs::read_to_string(self.root.join("calls.jsonl")) {
            for row in calls.lines() {
                assert_eq!(
                    serde_json::from_str::<Value>(row).unwrap()["phase"],
                    "version"
                );
            }
        }
        value
    }

    fn checked_report(&self, output: &Output, exit: i32, verdict: &str) -> Value {
        assert_eq!(
            output.status.code(),
            Some(exit),
            "{output:?}; fixture {}",
            self.root.display()
        );
        let value = report::read(&self.report).unwrap();
        assert_eq!(report::result(&value)["status"], verdict);
        assert_eq!(
            value["po_total"].as_u64().unwrap() as usize,
            value["obligations"].as_array().unwrap().len()
        );
        value
    }
}

#[test]
fn t38_baseline_and_policy_preconditions_stop_before_proof() {
    for case in [
        "missing-baseline",
        "bad-baseline",
        "missing-pin",
        "unreadable-pin",
        "changed-pin",
        "removed-id",
        "repointed-id",
        "missing-policy",
        "unpinned-policy",
        "copied-policy",
    ] {
        let f = Fixture::new(case);
        match case {
            "missing-baseline" => {
                std::fs::remove_file(f.root.join("approvals/baseline.json")).unwrap()
            }
            "bad-baseline" => f.write("approvals/baseline.json", "{"),
            "missing-pin" => std::fs::remove_file(f.root.join("approved.txt")).unwrap(),
            "unreadable-pin" => std::fs::set_permissions(
                f.root.join("approved.txt"),
                std::fs::Permissions::from_mode(0),
            )
            .unwrap(),
            "changed-pin" => f.write("approved.txt", "changed"),
            "removed-id" => f.write("models/models.json", "{}"),
            "repointed-id" => f.write(
                "models/models.json",
                json!({"MODEL-001":["other.eventb"]}).to_string(),
            ),
            "missing-policy" => std::fs::remove_file(f.root.join("project.json")).unwrap(),
            "unpinned-policy" => {
                let mut b = f.json("approvals/baseline.json");
                b["sha256"].as_object_mut().unwrap().remove("project.json");
                f.write("approvals/baseline.json", b.to_string());
            }
            "copied-policy" => f.write(
                "copy.json",
                std::fs::read(f.root.join("project.json")).unwrap(),
            ),
            _ => unreachable!(),
        }
        let extra = if case == "copied-policy" {
            vec!["--policy", "copy.json"]
        } else if case == "removed-id" {
            vec!["--model-id", "MODEL-099"]
        } else {
            vec![]
        };
        // An unknown selected ID is a CLI refusal, independently of baseline checks.
        if case == "removed-id" {
            f.write(
                "models/models.json",
                json!({"MODEL-099":["m.eventb"]}).to_string(),
            );
        }
        let output = f.run("gate", &extra);
        if case == "unreadable-pin" {
            std::fs::set_permissions(
                f.root.join("approved.txt"),
                std::fs::Permissions::from_mode(0o644),
            )
            .unwrap();
        }
        if case == "missing-baseline" || case == "bad-baseline" {
            assert_eq!(output.status.code(), Some(2), "{output:?}");
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("protection boundary unavailable")
            );
            assert!(!f.report.exists());
            assert!(!f.root.join("out/report.json.error.json").exists());
            assert!(!f.root.join("calls.jsonl").exists());
        } else {
            f.assert_preflight(&output, "gate_preflight_failure");
        }
    }
}

#[test]
fn t38_policy_version_configuration_is_strict() {
    let cases = [
        json!({}),
        json!([]),
        json!({"expected_tool_versions":null}),
        json!({"expected_tool_versions":[]}),
        json!({"expected_tool_versions":{"rossi":"","cvc5":"x"}}),
        json!({"expected_tool_versions":{"rossi":1,"cvc5":"x"}}),
        json!({"expected_tool_versions":{"rossi":"x","cvc5":" "}}),
        json!({"expected_tool_versions":{"rossi":"x"}}),
        json!({"expected_tool_versions":{"rossi":"x","cvc5":"x","other":"x"}}),
    ];
    for (i, config) in cases.into_iter().enumerate() {
        let f = Fixture::new(&format!("config-{i}"));
        f.fixture_pin_policy(config);
        f.assert_preflight(&f.run("gate", &[]), "gate_preflight_failure");
        assert!(
            !f.root.join("calls.jsonl").exists(),
            "invalid config cannot query tools"
        );
    }
}

#[test]
fn t38_versions_match_exactly_and_keep_actual_failure_status() {
    for (tool, kind, body, code) in [
        ("rossi", "case", "print('ROSSI 0.2.3')", 0),
        ("rossi", "suffix", "print('rossi 0.2.3-extra')", 0),
        (
            "cvc5",
            "build",
            "print('cvc5 1.4.2 [git wrong on branch HEAD]')",
            0,
        ),
        ("rossi", "empty", "print('  ')", 0),
        (
            "rossi",
            "nonzero",
            "print('query error',file=sys.stderr)",
            7,
        ),
        ("rossi", "timeout", "time.sleep(5)", 0),
    ] {
        let f = Fixture::new(kind);
        f.wrapper(
            tool,
            &format!("if phase=='version':\n    {body}\n    sys.exit({code})"),
        );
        let value = f.assert_preflight(&f.run("gate", &[]), "tool_preflight_failure");
        assert_eq!(value["tool"], tool);
        assert!(value["error"]["command"].as_array().unwrap()[1] == "--version");
        if kind != "timeout" {
            assert_eq!(value["error"]["exit_code"], code);
        }
        assert!(value["expected_tool_versions"].is_object());
    }
    let f = Fixture::new("trimmed-version");
    for tool in ["rossi", "cvc5"] {
        f.wrapper(tool,"if phase=='version':\n    p=subprocess.run([real,'--version'],capture_output=True,text=True)\n    print('  '+p.stdout.splitlines()[0]+'  ')\n    sys.exit(p.returncode)");
    }
    f.checked_report(&f.run("gate", &[]), 0, "PASS");
}

#[test]
fn t38_valid_candidate_and_verify_isolation() {
    let f = Fixture::new("valid-candidate");
    let mut manifest = f.json("models/models.json");
    manifest["MODEL-099"] = json!(["m.eventb"]);
    f.write("models/models.json", manifest.to_string());
    let value = f.checked_report(&f.run("gate", &["--model-id", "MODEL-099"]), 0, "PASS");
    assert!(value["po_total"].as_u64().unwrap() > 0);
    let paths: Vec<_> = value["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| (x["role"].as_str().unwrap(), x["path"].as_str().unwrap()))
        .collect();
    assert!(
        paths
            .iter()
            .any(|(role, path)| *role == "other" && path.ends_with("approvals/baseline.json"))
    );
    assert!(
        paths
            .iter()
            .any(|(role, path)| *role == "other" && path.ends_with("models.json"))
    );
    assert!(
        paths
            .iter()
            .any(|(role, path)| *role == "policy" && path.ends_with("project.json"))
    );
    assert!(
        f.json("approvals/baseline.json")["model_ids"]
            .get("MODEL-099")
            .is_none()
    );
    std::fs::remove_file(f.root.join("approvals/baseline.json")).unwrap();
    std::fs::remove_file(f.root.join("project.json")).unwrap();
    f.wrapper(
        "rossi",
        "if phase=='version':\n    print('rossi unrelated-version')\n    sys.exit(0)",
    );
    let standalone = f.checked_report(&f.run("verify", &[]), 0, "ALL_DISCHARGED");
    assert_eq!(standalone["operation"], "verify");
    assert!(standalone.get("gate").is_none());
    assert!(standalone["inputs"].as_array().unwrap().iter().any(
        |row| row["role"] == "other" && row["path"].as_str().unwrap().ends_with("models.json")
    ));
}

#[test]
fn t38_all_statuses_and_po_preconditions_have_explicit_verdicts() {
    for (statuses, expected) in [
        (vec![], policy::Verdict::Incomplete),
        (vec![Status::SmtDischarged], policy::Verdict::Pass),
        (vec![Status::NotDischarged], policy::Verdict::Fail),
        (vec![Status::Unknown], policy::Verdict::Incomplete),
        (vec![Status::Timeout], policy::Verdict::Incomplete),
        (vec![Status::Unsupported], policy::Verdict::Incomplete),
        (vec![Status::ToolError], policy::Verdict::Incomplete),
        (vec![Status::Stale], policy::Verdict::Incomplete),
        (vec![Status::Missing], policy::Verdict::Incomplete),
        (
            vec![
                Status::SmtDischarged,
                Status::NotDischarged,
                Status::Unknown,
                Status::Unsupported,
            ],
            policy::Verdict::Fail,
        ),
    ] {
        for (build, inventory) in [(true, true), (false, true), (true, false), (false, false)] {
            let rows = statuses
                .iter()
                .enumerate()
                .map(|(i, status)| policy::Outcome {
                    id: format!("m::po{i}/INV"),
                    kind: "INV".into(),
                    status: *status,
                    elapsed_ms: 0,
                    detail: None,
                    smt_checked: false,
                })
                .collect();
            let decision = policy::judge(build, inventory, rows);
            let wanted = if expected == policy::Verdict::Pass && (!build || !inventory) {
                policy::Verdict::Incomplete
            } else {
                expected
            };
            assert_eq!(
                decision.verdict, wanted,
                "{statuses:?},build={build},inventory={inventory}"
            );
        }
    }
}

#[test]
fn t38_inventory_faults_are_incomplete_and_reports_remain_valid() {
    for fault in ["zero", "missing", "corrupt", "absent"] {
        let f = Fixture::new(fault);
        if fault == "zero" {
            f.write("models/m.eventb", "CONTEXT empty\nEND\n");
        } else {
            let edit = match fault {
                "missing" => {
                    "p.write_text(p.read_text()+'\\n<!-- <org.eventb.core.poSequent name=\"not-enumerated\"/> -->\\n')"
                }
                "corrupt" => "p.write_text('not xml')",
                "absent" => "p.unlink()",
                _ => unreachable!(),
            };
            f.wrapper("rossi",&format!("if phase=='run':\n    result=subprocess.run([real,*sys.argv[1:]])\n    if result.returncode: sys.exit(result.returncode)\n    project=pathlib.Path(sys.argv[sys.argv.index('-o')+1])\n    p=next(project.glob('*.bpo'))\n    {edit}\n    sys.exit(0)"));
        }
        let value = f.checked_report(&f.run("gate", &[]), 2, "INCOMPLETE");
        let code = match fault {
            "zero" => "ZERO_PO",
            "missing" => "MISSING_PO",
            "corrupt" => "PARSE_FAILURE",
            "absent" => "NO_BPO_FILE",
            _ => unreachable!(),
        };
        assert!(
            value["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["code"] == code),
            "{fault}: {value}"
        );
    }
}

#[test]
fn source_components_bound_the_first_po_inventory() {
    let f = Fixture::new("missing-component");
    // One source, three declared components. The empty context legitimately
    // generates zero sequents and each independent machine generates one.
    let sibling = MODEL.replace("MACHINE m", "MACHINE sibling");
    f.write(
        "models/m.eventb",
        format!("CONTEXT empty\nEND\n{MODEL}{sibling}"),
    );
    let complete = f.checked_report(&f.run("gate", &[]), 0, "PASS");
    assert_eq!(complete["po_total"], 2);
    assert!(
        complete["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] == "SMT_DISCHARGED")
    );

    // Remove the entire exported component before the first artifact scan.
    // The remaining machine has no reference to it and still loads and solves.
    f.wrapper("rossi", "if phase=='run':\n    result=subprocess.run([real,*sys.argv[1:]])\n    if result.returncode: sys.exit(result.returncode)\n    project=pathlib.Path(sys.argv[sys.argv.index('-o')+1])\n    for p in project.glob('sibling.*'): p.unlink()\n    sys.exit(0)");
    let partial = f.checked_report(&f.run("gate", &[]), 2, "INCOMPLETE");
    assert_eq!(partial["build_ok"], true);
    assert_eq!(partial["po_total"], 1);
    assert_eq!(partial["obligations"][0]["status"], "SMT_DISCHARGED");
    assert_eq!(
        partial["obligations"][0]["id"],
        "m::INITIALISATION/inv1/INV"
    );
    assert!(
        partial["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["code"] == "MISSING_PO"
                && issue["message"].as_str().unwrap().contains("sibling.bpo"))
    );
}

#[test]
fn a_foreign_po_cannot_supply_proof_or_a_counterexample_for_the_selected_model() {
    for (selected_counterexample, foreign_counterexample) in
        [(false, false), (false, true), (true, false)]
    {
        let f = Fixture::new("foreign-component");
        if selected_counterexample {
            f.write("models/m.eventb", MODEL.replace("x := 0", "x := -1"));
        } else {
            f.write("models/m.eventb", "CONTEXT empty\nEND\n");
        }
        let mut foreign = MODEL.replace("MACHINE m", "MACHINE foreign");
        if foreign_counterexample {
            foreign = foreign.replace("x := 0", "x := -1");
        }
        f.write("foreign.eventb", foreign);
        // The wrapper adds an input behind the caller's back, then the real
        // Rossi and cvc5 generate and check every obligation normally.
        f.wrapper(
            "rossi",
            "if phase=='run': os.execv(real,[real,*sys.argv[1:],str(root/'foreign.eventb')])",
        );
        let (exit, verdict) = if selected_counterexample {
            (1, "FAIL")
        } else {
            (2, "INCOMPLETE")
        };
        let value = f.checked_report(&f.run("gate", &[]), exit, verdict);
        assert_eq!(
            value["scope"]["eventb_model_smt_checked"],
            selected_counterexample
        );
        assert!(value["issues"].as_array().unwrap().iter().any(|issue| {
            issue["message"]
                .as_str()
                .unwrap()
                .contains("unexpected foreign.bpo")
        }));
        let rows = value["obligations"].as_array().unwrap();
        assert_eq!(rows.len(), 1 + usize::from(selected_counterexample));
        let foreign = rows
            .iter()
            .find(|row| row["id"] == "foreign::INITIALISATION/inv1/INV")
            .unwrap();
        assert_eq!(foreign["status"], "TOOL_ERROR");
        assert!(
            foreign["detail"]
                .as_str()
                .unwrap()
                .contains(if foreign_counterexample {
                    "NOT_DISCHARGED"
                } else {
                    "SMT_DISCHARGED"
                })
        );
    }
}

#[test]
fn t38_output_must_not_replace_baseline_through_any_alias() {
    for alias in ["direct", "symlink", "hardlink", "diagnostic"] {
        let f = Fixture::new(alias);
        let original = f.hash("approvals/baseline.json");
        let out = match alias {
            "direct" => f.root.join("approvals/baseline.json"),
            "symlink" => {
                let p = f.root.join("alias.json");
                symlink(f.root.join("approvals/baseline.json"), &p).unwrap();
                p
            }
            "hardlink" => {
                let p = f.root.join("alias.json");
                std::fs::hard_link(f.root.join("approvals/baseline.json"), &p).unwrap();
                p
            }
            "diagnostic" => {
                let p = f.root.join("alias.json.error.json");
                symlink(f.root.join("approvals/baseline.json"), p).unwrap();
                f.root.join("alias.json")
            }
            _ => unreachable!(),
        };
        let run = f.run("gate", &["--out", out.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(2), "{run:?}");
        assert_eq!(f.hash("approvals/baseline.json"), original);
        assert!(
            !f.root.join("calls.jsonl").exists(),
            "collision must stop before querying tools"
        );
    }
}

#[test]
fn t38_input_drift_outranks_even_a_real_counterexample() {
    for fault in [
        "baseline-bytes",
        "new-valid-baseline",
        "policy",
        "manifest",
        "missing-manifest",
        "source",
        "po",
        "unreadable-pin",
    ] {
        for counterexample in [false, true] {
            let f = Fixture::new(&format!("drift-{fault}-{counterexample}"));
            if counterexample {
                f.write("models/m.eventb", MODEL.replace("x := 0", "x := -1"));
            }
            let original_base = f.hash("approvals/baseline.json");
            let original_manifest = f.hash("models/models.json");
            let edit = match fault {
                "baseline-bytes" => {
                    "p=root/'approvals/baseline.json'; p.write_text(p.read_text()+'\\n')"
                }
                "new-valid-baseline" => {
                    "(root/'approved.txt').write_text('new approved bytes'); p=root/'approvals/baseline.json'; b=json.loads(p.read_text()); import hashlib; b['sha256']['approved.txt']=hashlib.sha256((root/'approved.txt').read_bytes()).hexdigest(); p.write_text(json.dumps(b))"
                }
                "policy" => {
                    "p=root/'project.json'; p.write_text(p.read_text()+'\\n'); bpath=root/'approvals/baseline.json'; b=json.loads(bpath.read_text()); import hashlib; b['sha256']['project.json']=hashlib.sha256(p.read_bytes()).hexdigest(); bpath.write_text(json.dumps(b))"
                }
                "manifest" => {
                    "p=root/'models/models.json'; b=json.loads(p.read_text()); b['MODEL-099']=['other.eventb']; p.write_text(json.dumps(b))"
                }
                "missing-manifest" => "(root/'models/models.json').unlink()",
                "unreadable-pin" => "(root/'approved.txt').chmod(0)",
                "source" => "p=root/'models/m.eventb'; p.write_text(p.read_text()+'\\n')",
                "po" => {
                    "p=next((root/'out/pog').rglob('m.bpo')); p.write_text(p.read_text()+'\\n')"
                }
                _ => unreachable!(),
            };
            f.wrapper("cvc5",&format!("if phase=='run' and not (root/'edited').exists():\n    (root/'edited').touch()\n    {edit}"));
            let output = f.run("gate", &[]);
            if fault == "unreadable-pin" {
                std::fs::set_permissions(
                    f.root.join("approved.txt"),
                    std::fs::Permissions::from_mode(0o644),
                )
                .unwrap();
            }
            let value = f.checked_report(&output, 2, "INCOMPLETE");
            assert_eq!(value["po_total"], 1);
            assert_eq!(value["obligations"][0]["status"], "STALE");
            assert_eq!(value["scope"]["eventb_model_smt_checked"], true);
            if counterexample {
                assert!(
                    value["obligations"][0]["detail"]
                        .as_str()
                        .unwrap()
                        .contains("NOT_DISCHARGED")
                );
            }
            assert!(
                value["gate"]["reasons"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|r| r.as_str().unwrap().contains("STALE"))
            );
            let inputs = value["inputs"].as_array().unwrap();
            assert!(inputs.iter().any(|i| {
                i["path"]
                    .as_str()
                    .unwrap()
                    .ends_with("approvals/baseline.json")
                    && i["sha256"] == original_base
            }));
            assert!(inputs.iter().any(|i| {
                i["path"].as_str().unwrap().ends_with("models/models.json")
                    && i["sha256"] == original_manifest
            }));
            if fault == "new-valid-baseline" || fault == "policy" {
                let check = Command::new("timeout")
                    .args(["5s", BIN, "baseline"])
                    .current_dir(&f.root)
                    .output()
                    .unwrap();
                assert!(
                    check.status.success(),
                    "replacement baseline is valid yet cannot authorize this run: {check:?}"
                );
            }
        }
    }
}

#[test]
fn t38_solver_failures_build_failure_and_missing_source_never_pass() {
    for (fault, status, action) in [
        ("unknown", "UNKNOWN", "print('unknown'); sys.exit(0)"),
        (
            "unsupported",
            "UNSUPPORTED",
            "print('unsupported'); sys.exit(0)",
        ),
        (
            "tool-error",
            "TOOL_ERROR",
            "print('injected error',file=sys.stderr); sys.exit(9)",
        ),
        ("timeout", "TIMEOUT", "time.sleep(5)"),
    ] {
        let f = Fixture::new(fault);
        f.wrapper("cvc5", &format!("if phase=='run':\n    {action}"));
        let value = f.checked_report(&f.run("gate", &[]), 2, "INCOMPLETE");
        assert_eq!(value["po_total"], 1);
        assert_eq!(value["obligations"][0]["status"], status);
        assert_eq!(
            value["scope"]["eventb_model_smt_checked"],
            status != "TOOL_ERROR"
        );
        assert!(
            value["gate"]["reasons"]
                .as_array()
                .unwrap()
                .iter()
                .any(|r| r.as_str().unwrap().contains("m::INITIALISATION/inv1/INV"))
        );
    }
    for fault in ["build", "missing-source"] {
        let f = Fixture::new(fault);
        if fault == "build" {
            f.wrapper("rossi","if phase=='run':\n    print('injected export failure',file=sys.stderr)\n    sys.exit(9)");
        } else {
            std::fs::remove_file(f.root.join("models/m.eventb")).unwrap();
        }
        let value = f.checked_report(&f.run("gate", &[]), 2, "INCOMPLETE");
        assert_eq!(value["build_ok"], false);
        if fault == "missing-source" {
            assert!(value["gate"]["reasons"].to_string().contains("m.eventb"));
        }
    }
}

#[test]
fn t38_report_delivery_errors_exit_two_without_a_pass_summary() {
    for operation in ["gate", "verify"] {
        let f = Fixture::new(&format!("write-error-{operation}"));
        std::fs::create_dir_all(&f.report).unwrap();
        let output = f.run(operation, &[]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("cannot write verification report")
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains("PASS"));
    }
}

#[test]
fn t38_preflight_preserves_previous_report_without_reusing_it() {
    let f = Fixture::new("previous-pass");
    f.checked_report(&f.run("gate", &[]), 0, "PASS");
    let previous = std::fs::read(&f.report).unwrap();
    f.write("approved.txt", "changed since previous run");
    let output = f.run("gate", &[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("PASS"));
    assert_eq!(std::fs::read(&f.report).unwrap(), previous);
    assert_eq!(
        f.json("out/report.json.error.json")["artifact_type"],
        "gate_preflight_failure"
    );
}

#[test]
fn review_p2_same_file_duplicates_keep_metadata_without_solving_first_formula_twice() {
    for previous in [false, true] {
        let f = Fixture::new(&format!("ambiguous-occurrences-{previous}"));
        let old = if previous {
            f.checked_report(&f.run("gate", &[]), 0, "PASS");
            Some(std::fs::read(&f.report).unwrap())
        } else {
            None
        };
        f.write(
            "models/m.eventb",
            MODEL.replace(
                "@inv1 x >= 0",
                "@inv1 x >= 0\n @middle x >= 0\n @last x >= 1",
            ),
        );
        f.wrapper("rossi", "if phase=='run':\n    result=subprocess.run([real,*sys.argv[1:]])\n    if result.returncode: sys.exit(result.returncode)\n    project=pathlib.Path(sys.argv[sys.argv.index('-o')+1])\n    p=project/'m.bpo'\n    tree=ET.parse(p); doc=tree.getroot()\n    rows=[next(n for n in doc if n.tag=='org.eventb.core.poSequent' and n.attrib['name']==f'INITIALISATION/{label}/INV') for label in ['inv1','middle','last']]\n    for n in rows: doc.remove(n)\n    rows[2].set('name',rows[0].attrib['name'])\n    for n in rows: doc.append(n)\n    tree.write(p,encoding='utf-8')\n    sys.exit(0)");
        f.wrapper(
            "cvc5",
            "if phase=='run':\n    (root/'unexpected-solver-call').touch()",
        );
        let output = f.run("gate", &[]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(!f.root.join("unexpected-solver-call").exists());
        match old {
            Some(bytes) => assert_eq!(std::fs::read(&f.report).unwrap(), bytes),
            None => assert!(!f.report.exists()),
        }
        let diag = f.json("out/report.json.error.json");
        assert_eq!(diag["po_total"], 3);
        let rows = diag["raw_obligations"].as_array().unwrap();
        assert_eq!(
            rows.iter()
                .map(|r| r["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            [
                "m::INITIALISATION/inv1/INV",
                "m::INITIALISATION/middle/INV",
                "m::INITIALISATION/inv1/INV"
            ]
        );
        assert!(rows.iter().all(|r| r["status"] == "TOOL_ERROR"
            && r["elapsed_ms"] == 0
            && r["detail"].as_str().unwrap().contains("not solved")));
        assert!(
            diag["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["code"] == "DUPLICATE_PO")
        );
        assert!(
            !diag["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["code"] == "ZERO_PO")
        );
    }
}

#[test]
fn review_p1_outputs_preserve_current_po_artifacts() {
    for operation in ["gate", "verify"] {
        for diagnostic in [false, true] {
            for hardlink in [false, true] {
                let f = Fixture::new(&format!("po-output-{operation}-{diagnostic}-{hardlink}"));
                let expected = if operation == "verify" {
                    "ALL_DISCHARGED"
                } else {
                    "PASS"
                };
                f.checked_report(&f.run(operation, &[]), 0, expected);
                let previous = std::fs::read(&f.report).unwrap();
                // The diagnostic variant must exercise the duplicate-inventory writer.
                if diagnostic && operation == "gate" {
                    f.wrapper("rossi", &format!("{DUPLICATE_EXPORT}    sys.exit(0)"));
                }
                let target = if diagnostic {
                    "out/report.json.error.json"
                } else {
                    "out/report.json"
                };
                let link = if hardlink {
                    "os.link(p, out)"
                } else {
                    "out.symlink_to(p)"
                };
                f.wrapper("cvc5", &format!(
                    "if phase=='run' and not (root/'po-before').exists():\n    p=max((root/'out/pog').rglob('m.bpo'), key=lambda p:p.stat().st_mtime_ns)\n    (root/'po-before').write_bytes(p.read_bytes())\n    (root/'po-path').write_text(str(p))\n    out=root/{target}\n    if out.exists(): out.unlink()\n    {link}",
                    target=json!(target)
                ));
                let output = f.run(operation, &[]);
                assert_eq!(output.status.code(), Some(2), "{output:?}");
                assert!(String::from_utf8_lossy(&output.stderr).contains("overlaps"));
                let po = std::fs::read_to_string(f.root.join("po-path")).unwrap();
                assert_eq!(
                    std::fs::read(po).unwrap(),
                    std::fs::read(f.root.join("po-before")).unwrap()
                );
                if diagnostic {
                    assert_eq!(std::fs::read(&f.report).unwrap(), previous);
                }
            }
        }
    }
}

#[test]
fn review_p1_duplicate_report_ids_across_files_are_rejected() {
    for previous in [false, true] {
        for counterexample in [false, true] {
            for duplicate in [false, true] {
                let f = Fixture::new(&format!("po-id-{previous}-{counterexample}-{duplicate}"));
                let old = if previous {
                    f.checked_report(&f.run("gate", &[]), 0, "PASS");
                    Some(std::fs::read(&f.report).unwrap())
                } else {
                    None
                };
                let model = if counterexample {
                    MODEL.replace("x := 0", "x := -1")
                } else {
                    MODEL.to_string()
                };
                if duplicate {
                    f.write("models/m.eventb", model);
                    f.wrapper("rossi", &format!("{DUPLICATE_EXPORT}    sys.exit(0)"));
                } else {
                    let second = model.replace("MACHINE m", "MACHINE m2");
                    f.write("models/m.eventb", format!("{model}{second}"));
                }
                let output = f.run("gate", &[]);
                if duplicate {
                    assert_eq!(output.status.code(), Some(2), "{output:?}");
                    match old {
                        Some(bytes) => assert_eq!(std::fs::read(&f.report).unwrap(), bytes),
                        None => assert!(!f.report.exists()),
                    }
                    let diag = f.json("out/report.json.error.json");
                    assert_eq!(diag["artifact_type"], "gate_inventory_failure");
                    assert!(diag.get("schema_version").is_none() && diag.get("gate").is_none());
                    let raw = diag["raw_obligations"].as_array().unwrap();
                    assert_eq!(raw.len(), 2);
                    assert_eq!(raw[0]["id"], raw[1]["id"]);
                    assert!(raw.iter().all(|row| row["status"]
                        == if counterexample {
                            "NOT_DISCHARGED"
                        } else {
                            "SMT_DISCHARGED"
                        }));
                    assert!(
                        diag["issues"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|issue| issue["code"] == "DUPLICATE_PO"
                                && issue["obligation_id"] == raw[0]["id"])
                    );
                } else {
                    let value = f.checked_report(
                        &output,
                        if counterexample { 1 } else { 0 },
                        if counterexample { "FAIL" } else { "PASS" },
                    );
                    assert_eq!(value["po_total"], 2);
                    assert_ne!(value["obligations"][0]["id"], value["obligations"][1]["id"]);
                }
            }
        }
    }
}

#[test]
fn t38_r1_duplicates_keep_each_observation_and_previous_report() {
    for previous in [false, true] {
        for observation in ["discharged", "mixed", "context-stale"] {
            let f = Fixture::new(&format!("duplicate-{previous}-{observation}"));
            let original = if previous {
                f.checked_report(&f.run("gate", &[]), 0, "PASS");
                Some(std::fs::read(&f.report).unwrap())
            } else {
                None
            };
            f.wrapper("rossi", &format!("{DUPLICATE_EXPORT}    sys.exit(0)"));
            if observation == "mixed" {
                // Deliberately inconsistent solver responses test retention;
                // neither response can authorize a verdict for duplicate IDs.
                f.wrapper("cvc5","if phase=='run':\n    p=root/'solver-count'; n=int(p.read_text()) if p.exists() else 0; p.write_text(str(n+1))\n    print('sat' if n==0 else 'unknown')\n    sys.exit(0)");
            } else if observation == "context-stale" {
                f.wrapper("cvc5","if phase=='run':\n    (root/'approved.txt').write_text('changed during solving')");
            }
            let output = f.run("gate", &[]);
            assert_eq!(output.status.code(), Some(2), "{output:?}");
            assert!(!String::from_utf8_lossy(&output.stdout).contains("PASS"));
            match original {
                Some(bytes) => assert_eq!(std::fs::read(&f.report).unwrap(), bytes),
                None => assert!(!f.report.exists()),
            }
            let diag = f.json("out/report.json.error.json");
            assert_eq!(diag["artifact_type"], "gate_inventory_failure");
            assert_eq!(diag["format_version"], 1);
            assert_eq!(diag["verification_started"], true);
            assert!(diag.get("schema_version").is_none() && diag.get("gate").is_none());
            assert_eq!(diag["po_total"], 2);
            let raw = diag["raw_obligations"].as_array().unwrap();
            let rows = diag["obligations"].as_array().unwrap();
            assert_eq!((raw.len(), rows.len()), (2, 2));
            for row in raw.iter().chain(rows) {
                assert_eq!(row["id"], "m::INITIALISATION/inv1/INV");
            }
            if observation == "mixed" {
                assert_eq!(raw[0]["status"], "NOT_DISCHARGED");
                assert_eq!(raw[1]["status"], "UNKNOWN");
            } else {
                assert!(raw.iter().all(|row| row["status"] == "SMT_DISCHARGED"));
            }
            if observation == "context-stale" {
                assert!(rows.iter().all(|row| row["status"] == "STALE"));
            } else {
                assert_eq!(raw, rows);
            }
            assert!(
                diag["issues"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|x| x["code"] == "DUPLICATE_PO")
            );
            let path = f.root.join("out/report.json.error.json");
            assert!(report::read(&path).is_err());
            for consumer in ["report", "feedback", "escalate"] {
                let out = f.root.join(format!("consumer-{consumer}.md"));
                let checked = Command::new("timeout")
                    .args(["5s", BIN, consumer])
                    .arg(&path)
                    .arg("--out")
                    .arg(&out)
                    .output()
                    .unwrap();
                assert_eq!(checked.status.code(), Some(2), "{consumer}: {checked:?}");
                assert!(!out.exists());
            }
        }
    }
}

#[test]
fn t38_r1_failed_preflight_protects_all_known_pins_and_manifests() {
    for invalid_policy in [false, true] {
        for target in ["pinned-file", "other-manifest"] {
            for alias in ["direct", "symlink", "hardlink"] {
                let f = Fixture::new(&format!("guard-{invalid_policy}-{target}-{alias}"));
                let mut report = f.root.join("guard");
                let diagnostic = f.root.join("guard.error.json");
                let victim = if target == "pinned-file" {
                    f.root.join("approved.txt")
                } else {
                    std::fs::create_dir(f.root.join("other")).unwrap();
                    f.write(
                        "other/models.json",
                        json!({"MODEL-002":["m2.eventb"]}).to_string(),
                    );
                    let mut b = f.json("approvals/baseline.json");
                    b["model_ids"]["MODEL-002"] = json!(["other/m2.eventb"]);
                    f.write("approvals/baseline.json", b.to_string());
                    f.root.join("other/models.json")
                };
                let before = std::fs::read(&victim).unwrap();
                if alias == "direct" {
                    if target == "pinned-file" {
                        f.write("guard.error.json", &before);
                        let mut b = f.json("approvals/baseline.json");
                        b["sha256"]["guard.error.json"] = json!(f.hash("guard.error.json"));
                        f.write("approvals/baseline.json", b.to_string());
                    } else {
                        report = victim.clone();
                    }
                } else if alias == "symlink" {
                    symlink(&victim, &diagnostic).unwrap();
                } else {
                    std::fs::hard_link(&victim, &diagnostic).unwrap();
                }
                if invalid_policy {
                    f.fixture_pin_policy(json!({}));
                }
                let diagnostic_before = std::fs::read(&diagnostic).ok();
                let output = f.run("gate", &["--out", report.to_str().unwrap()]);
                assert_eq!(output.status.code(), Some(2), "{output:?}");
                assert_eq!(std::fs::read(&victim).unwrap(), before);
                match diagnostic_before {
                    Some(bytes) => assert_eq!(std::fs::read(&diagnostic).unwrap(), bytes),
                    None => assert!(!diagnostic.exists()),
                }
                assert!(!f.root.join("calls.jsonl").exists());
            }
        }
    }
}

#[test]
fn t38_r1_nonregular_pins_refuse_without_waiting_for_fifo_content() {
    for late in [false, true] {
        for target in ["approved.txt", "project.json", "approvals/baseline.json"] {
            let f = Fixture::new(&format!("fifo-{late}-{}", target.replace('/', "_")));
            if late {
                f.wrapper("cvc5",&format!("if phase=='run' and not (root/'fifo-created').exists():\n    (root/'fifo-created').touch()\n    p=root/{}; p.unlink(); os.mkfifo(p)",json!(target)));
            } else {
                let path = f.root.join(target);
                std::fs::remove_file(&path).unwrap();
                let result = Command::new("timeout")
                    .args(["3s", "mkfifo"])
                    .arg(path)
                    .output()
                    .unwrap();
                assert!(result.status.success());
            }
            let output = f.run_bounded("gate", &[], "3s");
            assert_eq!(
                output.status.code(),
                Some(2),
                "{target},late={late}: {output:?}"
            );
            if late {
                let value = f.checked_report(&output, 2, "INCOMPLETE");
                assert!(
                    value["obligations"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|row| row["status"] == "STALE")
                );
            } else {
                assert!(!f.root.join("calls.jsonl").exists());
                assert!(String::from_utf8_lossy(&output.stderr).contains("not a regular file"));
                assert!(!f.report.exists());
            }
        }
    }
}

#[test]
fn t38_r1_drift_keeps_original_failed_export_diagnostics() {
    for drift in [false, true] {
        let f = Fixture::new(&format!("export-diagnostic-{drift}"));
        let edit = if drift {
            "    (root/'approved.txt').write_text('changed')\n"
        } else {
            ""
        };
        f.wrapper("rossi",&format!("if phase=='run':\n{edit}    print('T38_R1_BUILD_STDOUT',flush=True)\n    print('T38_R1_BUILD_STDERR',file=sys.stderr,flush=True)\n    sys.exit(9)"));
        let output = f.run("gate", &[]);
        let value = f.checked_report(&output, 2, "INCOMPLETE");
        assert_eq!(value["build_ok"], false);
        assert!(
            value["gate"]["reasons"]
                .to_string()
                .contains("T38_R1_BUILD_STDOUT")
        );
        assert!(
            value["gate"]["reasons"]
                .to_string()
                .contains("T38_R1_BUILD_STDERR")
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("T38_R1_BUILD_STDERR"));
        if drift {
            assert!(value["gate"]["reasons"].to_string().contains("STALE"));
        }
    }
}

#[test]
fn t38_r1_duplicate_diagnostic_rechecks_late_output_aliases() {
    let f = Fixture::new("duplicate-late-alias");
    f.checked_report(&f.run("gate", &[]), 0, "PASS");
    let previous = std::fs::read(&f.report).unwrap();
    let protected = f.hash("approved.txt");
    f.wrapper("rossi",&format!("{DUPLICATE_EXPORT}    (root/'out/report.json.error.json').symlink_to(root/'approved.txt')\n    sys.exit(0)"));
    let output = f.run("gate", &[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert_eq!(f.hash("approved.txt"), protected);
    assert_eq!(std::fs::read(&f.report).unwrap(), previous);
    assert!(String::from_utf8_lossy(&output.stderr).contains("overlaps"));
}

#[test]
fn t38_r1_raw_duplicate_rows_survive_both_freshness_layers() {
    for drift in ["source", "po", "context"] {
        for response in ["counterexample", "tool-error"] {
            let f = Fixture::new(&format!("raw-{drift}-{response}"));
            f.checked_report(&f.run("gate", &[]), 0, "PASS");
            let previous = std::fs::read(&f.report).unwrap();
            f.wrapper("rossi", &format!("{DUPLICATE_EXPORT}    sys.exit(0)"));
            let edit = match drift {
                "source" => "p=root/'models/m.eventb'; p.write_text(p.read_text()+'\\n')",
                "po" => {
                    "p=pathlib.Path((root/'current-project').read_text())/'m.bpo'; p.write_text(p.read_text()+'\\n')"
                }
                "context" => "(root/'approved.txt').write_text('changed during solving')",
                _ => unreachable!(),
            };
            // Select this run's PO artifact; the previous report's artifacts
            // remain untouched and must not be mistaken for the current run.
            let first = if response == "counterexample" {
                "print('sat'); sys.exit(0)"
            } else {
                "print('T38_R1_ORIGINAL_SOLVER_DETAIL',file=sys.stderr); sys.exit(9)"
            };
            f.wrapper("cvc5",&format!("if phase=='run':\n    p=root/'raw-count'; n=int(p.read_text()) if p.exists() else 0; p.write_text(str(n+1))\n    if n==0:\n        {edit}\n        {first}\n    print('unknown'); sys.exit(0)"));
            let output = f.run("gate", &[]);
            assert_eq!(output.status.code(), Some(2), "{output:?}");
            assert_eq!(std::fs::read(&f.report).unwrap(), previous);
            let diag = f.json("out/report.json.error.json");
            let raw = diag["raw_obligations"].as_array().unwrap();
            let rows = diag["obligations"].as_array().unwrap();
            assert_eq!((raw.len(), rows.len()), (2, 2));
            assert_eq!(
                raw[0]["status"],
                if response == "counterexample" {
                    "NOT_DISCHARGED"
                } else {
                    "TOOL_ERROR"
                }
            );
            assert_eq!(raw[1]["status"], "UNKNOWN");
            assert!(
                raw.iter()
                    .chain(rows)
                    .all(|row| row["id"] == "m::INITIALISATION/inv1/INV")
            );
            assert!(rows.iter().all(|row| row["status"] == "STALE"));
            if response == "tool-error" {
                assert!(
                    raw[0]["detail"]
                        .as_str()
                        .unwrap()
                        .contains("T38_R1_ORIGINAL_SOLVER_DETAIL")
                );
            }
        }
    }
}

#[test]
fn t38_r1_duplicate_diagnostic_write_error_preserves_previous_report() {
    let f = Fixture::new("duplicate-diagnostic-write-error");
    f.checked_report(&f.run("gate", &[]), 0, "PASS");
    let previous = std::fs::read(&f.report).unwrap();
    std::fs::create_dir(f.root.join("out/report.json.error.json")).unwrap();
    f.wrapper("rossi", &format!("{DUPLICATE_EXPORT}    sys.exit(0)"));
    let output = f.run("gate", &[]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("cannot write inventory failure diagnostic")
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("PASS"));
    assert_eq!(std::fs::read(&f.report).unwrap(), previous);
}

#[test]
fn t38_r1_actual_manifest_source_and_po_reads_refuse_fifos() {
    for stage in [
        "initial-manifest",
        "initial-source",
        "initial-po",
        "late-source",
        "late-po",
    ] {
        let f = Fixture::new(stage);
        if stage == "initial-manifest" {
            let mut b = f.json("approvals/baseline.json");
            b["sha256"]["models/models.json"] = json!(f.hash("models/models.json"));
            f.write("approvals/baseline.json", b.to_string());
            std::fs::remove_file(f.root.join("models/models.json")).unwrap();
            let result = Command::new("timeout")
                .args(["3s", "mkfifo"])
                .arg(f.root.join("models/models.json"))
                .output()
                .unwrap();
            assert!(result.status.success());
        } else if stage == "initial-source" {
            std::fs::remove_file(f.root.join("models/m.eventb")).unwrap();
            let result = Command::new("timeout")
                .args(["3s", "mkfifo"])
                .arg(f.root.join("models/m.eventb"))
                .output()
                .unwrap();
            assert!(result.status.success());
        } else if stage == "initial-po" {
            f.wrapper("rossi","if phase=='run':\n    result=subprocess.run([real,*sys.argv[1:]])\n    if result.returncode: sys.exit(result.returncode)\n    project=pathlib.Path(sys.argv[sys.argv.index('-o')+1]); p=next(project.glob('*.bpo')); p.unlink(); os.mkfifo(p)\n    sys.exit(0)");
        } else {
            let mut b = f.json("approvals/baseline.json");
            b["sha256"]["models/m.eventb"] = json!(f.hash("models/m.eventb"));
            f.write("approvals/baseline.json", b.to_string());
            let target = if stage == "late-source" {
                "root/'models/m.eventb'"
            } else {
                "next((root/'out/pog').rglob('m.bpo'))"
            };
            f.wrapper(
                "cvc5",
                &format!("if phase=='run':\n    p={target}; p.unlink(); os.mkfifo(p)"),
            );
        }
        let output = f.run_bounded("gate", &[], "3s");
        assert_eq!(output.status.code(), Some(2), "{stage}: {output:?}");
        if stage == "initial-manifest" {
            assert!(!f.root.join("calls.jsonl").exists());
            assert!(!f.report.exists());
            assert!(String::from_utf8_lossy(&output.stderr).contains("not a regular file"));
        } else {
            let value = f.checked_report(&output, 2, "INCOMPLETE");
            assert!(
                value["gate"]["reasons"]
                    .to_string()
                    .contains("not a regular file")
            );
            if stage.starts_with("late") {
                assert!(
                    value["obligations"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|row| row["status"] == "STALE")
                );
            } else {
                assert_eq!(value["po_total"], 0);
            }
        }
    }
}

#[test]
fn review_p2_unicode_ids_are_preserved_in_failure_diagnostics_only() {
    for old in [false, true] {
        let f = Fixture::new("unicode-report");
        f.write("models/m.eventb", MODEL.replace("@inv1", "@inv_α"));
        if old {
            std::fs::create_dir_all(f.report.parent().unwrap()).unwrap();
            std::fs::write(&f.report, b"old formal report\n").unwrap();
        }
        let output = f.run("gate", &[]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let diagnostic = f.json("out/report.json.error.json");
        assert_eq!(diagnostic["artifact_type"], "report_format_failure");
        assert!(diagnostic.get("schema_version").is_none());
        assert!(diagnostic.get("gate").is_none());
        let rejected = &diagnostic["rejected_report"];
        assert_eq!(
            rejected["obligations"][0]["id"],
            "m::INITIALISATION/inv_α/INV"
        );
        assert_eq!(rejected["obligations"][0]["status"], "SMT_DISCHARGED");
        assert!(report::validate(rejected).is_err());
        if old {
            assert_eq!(std::fs::read(&f.report).unwrap(), b"old formal report\n");
        } else {
            assert!(!f.report.exists());
        }
    }
}

#[test]
fn review_p2_scope_requires_solver_evidence_not_just_obligations() {
    for (label, model, expected_scope, exit) in [
        (
            "all-unsupported",
            MODEL.replace("x >= 0", "∀z·z ∈ ℤ ⇒ x >= 0"),
            false,
            2,
        ),
        (
            "mixed",
            MODEL.replace("@inv1 x >= 0", "@inv1 x >= 0\n @inv2 ∀z·z ∈ ℤ ⇒ x >= 0"),
            true,
            2,
        ),
        ("sat", MODEL.replace("x := 0", "x := -1"), true, 1),
        ("unsat", MODEL.to_string(), true, 0),
    ] {
        let f = Fixture::new(label);
        f.write("models/m.eventb", model);
        let output = f.run("gate", &[]);
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        let value = report::read(&f.report).unwrap();
        assert!(value["po_total"].as_u64().unwrap() > 0);
        assert_eq!(value["scope"]["eventb_model_smt_checked"], expected_scope);
        if !expected_scope {
            assert!(
                value["obligations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|row| row["status"] == "UNSUPPORTED")
            );
            let calls = std::fs::read_to_string(f.root.join("calls.jsonl")).unwrap();
            assert!(!calls.lines().any(|line| {
                let call: Value = serde_json::from_str(line).unwrap();
                call["tool"] == "cvc5" && call["phase"] == "run"
            }));
        }
    }
}

#[test]
fn review_p2_new_po_artifacts_during_solving_invalidate_the_inventory() {
    for (fault, edit, stale) in [
        (
            "new-bpo",
            "p.with_name('added.bpo').write_bytes(p.read_bytes())",
            true,
        ),
        ("new-fifo", "os.mkfifo(p.with_name('added.bpo'))", true),
        ("removed-bpo", "p.unlink()", true),
        (
            "unrelated-text",
            "p.with_name('notes.txt').write_text('not a PO')",
            false,
        ),
        (
            "other-run",
            "q=p.parent.parent/'other-run'; q.mkdir(); (q/'added.bpo').write_bytes(p.read_bytes())",
            false,
        ),
    ] {
        for counterexample in [false, true] {
            let f = Fixture::new(fault);
            if counterexample {
                f.write("models/m.eventb", MODEL.replace("x := 0", "x := -1"));
            }
            f.wrapper(
                "cvc5",
                &format!(
                    "if phase=='run':\n    p=next((root/'out/pog').rglob('m.bpo'))\n    {edit}"
                ),
            );
            let (exit, verdict) = if stale {
                (2, "INCOMPLETE")
            } else if counterexample {
                (1, "FAIL")
            } else {
                (0, "PASS")
            };
            let value = f.checked_report(&f.run("gate", &[]), exit, verdict);
            assert_eq!(value["po_total"], 1);
            assert_eq!(value["scope"]["eventb_model_smt_checked"], true);
            if stale {
                assert_eq!(value["obligations"][0]["status"], "STALE");
                let detail = value["obligations"][0]["detail"].as_str().unwrap();
                assert!(detail.contains(if counterexample {
                    "NOT_DISCHARGED"
                } else {
                    "SMT_DISCHARGED"
                }));
                assert!(
                    value["gate"]["reasons"]
                        .to_string()
                        .contains(if fault == "removed-bpo" {
                            "m.bpo"
                        } else {
                            "added.bpo"
                        })
                );
                assert!(
                    value["inputs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|row| !row["path"].as_str().unwrap().ends_with("added.bpo"))
                );
            }
        }
    }
}
