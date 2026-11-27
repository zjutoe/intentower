//! P2-5: repair permissions come from real parsed refinement structure.
//! All models and baselines are disposable; verify runs real Rossi/cvc5.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

use intentower_cli::gate::provenance;
use serde_json::json;

const BIN: &str = env!("CARGO_BIN_EXE_intentower");

fn machine(name: &str, parent: Option<(&str, &str)>, variable: &str, initial: i32) -> String {
    let refinement = parent
        .map(|(name, _)| format!("REFINES {name}\n"))
        .unwrap_or_default();
    let glue = parent
        .map(|(_, abstract_variable)| format!(" @glue {abstract_variable} = {variable}\n"))
        .unwrap_or_default();
    format!(
        "MACHINE {name}\n{refinement}VARIABLES {variable}\nINVARIANTS\n @inv1 {variable} >= 0\n{glue}EVENTS\n EVENT INITIALISATION\n THEN\n  @act1 {variable} := {initial}\n END\nEND\n"
    )
}

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str, files: &[(&str, String)]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "feedback-target-{}-{}-{label}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(root.join("tmp")).unwrap();
        for (path, body) in files {
            std::fs::write(root.join(path), body).unwrap();
        }
        std::fs::write(
            root.join("models.json"),
            json!({"MODEL-901": files.iter().map(|(path, _)| path).collect::<Vec<_>>()})
                .to_string(),
        )
        .unwrap();
        let fixture = Self(root);
        let verified = fixture.run(&[
            "verify",
            ".",
            "--model-id",
            "MODEL-901",
            "--out",
            "evidence",
            "--timeout-secs",
            "5",
        ]);
        assert!(
            matches!(verified.status.code(), Some(1 | 2)),
            "{verified:?}"
        );
        let report: serde_json::Value =
            serde_json::from_slice(&std::fs::read(fixture.0.join("evidence/report.json")).unwrap())
                .unwrap();
        assert_eq!(report["build_ok"], true, "{verified:?}");
        assert!(report["po_total"].as_u64().unwrap() > 0);
        fixture
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("timeout")
            .args(["25s", BIN])
            .args(args)
            .current_dir(&self.0)
            .env("TMPDIR", self.0.join("tmp"))
            .output()
            .unwrap()
    }

    fn feedback(&self) -> Output {
        self.run(&["feedback", "evidence/report.json", "--out", "packet.md"])
    }

    fn rejected(&self, message: &str) {
        let output = self.feedback();
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(message),
            "{output:?}"
        );
        assert!(!self.0.join("packet.md").exists());
    }

    fn pin(&self, path: &str) {
        std::fs::create_dir(self.0.join("approvals")).unwrap();
        let hash = provenance::sha256(&std::fs::read(self.0.join(path)).unwrap());
        std::fs::write(
            self.0.join("approvals/baseline.json"),
            json!({"sha256":{path:hash},"model_ids":{}}).to_string(),
        )
        .unwrap();
    }
}

fn pair() -> Vec<(&'static str, String)> {
    vec![
        ("base.eventb", machine("base", None, "x", 0)),
        ("leaf.eventb", machine("leaf", Some(("base", "x")), "y", -1)),
    ]
}

#[test]
fn a_comment_cannot_authorize_an_abstract_source() {
    let f = Fixture::new(
        "comment",
        &[(
            "base.eventb",
            format!("// REFINES imaginary\n{}", machine("base", None, "x", -1)),
        )],
    );
    f.rejected("expected one refinement leaf");
}

#[test]
fn a_chain_only_authorizes_the_leaf_and_keeps_its_ancestors_read_only() {
    let f = Fixture::new(
        "chain",
        &[
            (
                "base.eventb",
                format!("// REFINES comment only\n{}", machine("base", None, "x", 0)),
            ),
            (
                "middle.eventb",
                machine("middle", Some(("base", "x")), "y", 0),
            ),
            (
                "leaf.eventb",
                machine("leaf", Some(("middle", "y")), "z", -1),
            ),
        ],
    );
    let output = f.feedback();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let packet = std::fs::read_to_string(f.0.join("packet.md")).unwrap();
    assert!(packet.contains("- 可写：`./leaf.eventb`\n"), "{packet}");
    assert!(
        packet.contains("- 只读：`./base.eventb`, `./middle.eventb`\n"),
        "{packet}"
    );
}

#[test]
fn branching_refinements_refuse_to_guess_a_writable_leaf() {
    let mut files = pair();
    files.push((
        "other.eventb",
        machine("other", Some(("base", "x")), "z", 0),
    ));
    Fixture::new("branches", &files).rejected("expected one refinement leaf to repair, found 2");
}

#[test]
fn a_leaf_sharing_a_file_with_an_abstract_machine_is_not_writable() {
    let files = pair();
    Fixture::new(
        "merged",
        &[("merged.eventb", format!("{}\n{}", files[0].1, files[1].1))],
    )
    .rejected("shares its source file with read-only components");
}

#[test]
fn a_leaf_sharing_a_file_with_a_context_is_not_writable() {
    let mut files = pair();
    files[1]
        .1
        .push_str("\nCONTEXT ctx\nCONSTANTS k\nAXIOMS\n @axm1 k = 0\nEND\n");
    Fixture::new("context", &files).rejected("shares its source file with read-only components");
}

#[test]
fn pinned_leaf_paths_and_their_aliases_are_never_authorized() {
    for alias in ["direct", "symlink", "hardlink"] {
        let f = Fixture::new(alias, &pair());
        let pinned = if alias == "direct" {
            "leaf.eventb"
        } else {
            "protected.eventb"
        };
        if alias == "symlink" {
            std::os::unix::fs::symlink(Path::new("leaf.eventb"), f.0.join(pinned)).unwrap();
        } else if alias == "hardlink" {
            std::fs::hard_link(f.0.join("leaf.eventb"), f.0.join(pinned)).unwrap();
        }
        f.pin(pinned);
        f.rejected("pinned read-only input");
    }
}

#[test]
fn an_unpinned_leaf_remains_writable_with_a_pinned_abstract_model() {
    let f = Fixture::new("normal", &pair());
    f.pin("base.eventb");
    let output = f.feedback();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

#[test]
fn explicit_candidate_only_asserts_the_ast_choice() {
    let f = Fixture::new("explicit-candidate", &pair());
    let rejected = f.run(&[
        "feedback",
        "evidence/report.json",
        "--out",
        "packet.md",
        "--candidate",
        "base.eventb",
    ]);
    assert_eq!(rejected.status.code(), Some(2), "{rejected:?}");
    assert!(
        String::from_utf8_lossy(&rejected.stderr)
            .contains("does not match the unique refinement leaf"),
        "{rejected:?}"
    );
    assert!(!f.0.join("packet.md").exists());
    let accepted = f.run(&[
        "feedback",
        "evidence/report.json",
        "--out",
        "packet.md",
        "--candidate",
        "./leaf.eventb",
    ]);
    assert_eq!(accepted.status.code(), Some(0), "{accepted:?}");

    let mut files = pair();
    files.push((
        "other.eventb",
        machine("other", Some(("base", "x")), "z", 0),
    ));
    let ambiguous = Fixture::new("explicit-ambiguous", &files);
    let rejected = ambiguous.run(&[
        "feedback",
        "evidence/report.json",
        "--out",
        "packet.md",
        "--candidate",
        "leaf.eventb",
    ]);
    assert_eq!(rejected.status.code(), Some(2), "{rejected:?}");
    assert!(
        String::from_utf8_lossy(&rejected.stderr).contains("found 2"),
        "{rejected:?}"
    );
    assert!(!ambiguous.0.join("packet.md").exists());
}
