"""Observe SPEC-005 on the real Gate CLI, including two single-edit mutants."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "tests"))
from gate_test_project import gate_test_project

SRC = Path("crates/intentower-cli/src")
POLICY, CONTEXT, MAIN = SRC / "gate/policy.rs", SRC / "gate_context.rs", SRC / "main.rs"
PIN = {
    POLICY: "77059ce71b22afc65282a38eb1f331041482e47592fd522a33e0c3634042086d",
    CONTEXT: "7cbe77bf13640de8a9e791548dcd5d882f12ba1bafdba2fa5c20cc4db65bfee2",
    MAIN: "85c734040b45cc909060eb3067c97c55442e76baad1f22557ffc7cdba9b9080a",
}
MUTATIONS = {
    "A_skip_counterexample": (POLICY, "            outcome.mark_stale(&reason);",
        "            if outcome.status != Status::NotDischarged { outcome.mark_stale(&reason); }"),
    "B_restore_old_verdict": (CONTEXT, "        stale.reasons.extend(changed);",
        "        stale.reasons.extend(changed);\n        stale.verdict = decision.verdict;"),
}
MODEL = """MACHINE m
VARIABLES x
INVARIANTS
 @first x >= 0
 @second x >= 1
EVENTS
 EVENT INITIALISATION
 THEN
  @assign x := VALUE
 END
END
"""

# The solver receives real Rossi obligations. In the mixed and undecided fixtures,
# only the designated UNKNOWN response is injected, as an explicit input state.
SOLVER_WRAPPER = """import os, sys
from pathlib import Path
if '--version' not in sys.argv:
    first = not Path('solved-once').exists()
    if first:
        Path('solved-once').touch()
        if os.environ['DRIFT_A'] == '1':
            source, = Path('out/pog').rglob('m.bpo')
            source.with_name('added.bpo').write_bytes(source.read_bytes())
        if os.environ['DRIFT_B'] == '1':
            Path('models/models.json').unlink()
    rows = os.environ['DRIFT_ROWS']
    if rows == 'undecided' or (rows == 'mixed' and not first):
        print('unknown')
        sys.exit(0)
os.execv(os.environ['REAL_CVC5'], [os.environ['REAL_CVC5'], *sys.argv[1:]])
"""


def replace_once(body, old, new):
    if body.count(old) != 1:
        raise ValueError(f"source occurrence mismatch: {old}")
    return body.replace(old, new)


def observe(body, at, expr):
    log = 'eprintln!("DRIFT_TRACE {}", serde_json::json!(' + expr + '));'
    return replace_once(body, at, log + "\n    " + at)


def instrument(source, variant):
    src = {path: (ROOT / path).read_text() for path in PIN}
    for path, digest in PIN.items():
        if hashlib.sha256(src[path].encode()).hexdigest() != digest:
            raise ValueError(f"wrong source revision: {path}")
    if variant in MUTATIONS:
        path, before, after = MUTATIONS[variant]
        src[path] = replace_once(src[path], before, after)
    states = "outcomes.iter().map(|r| r.status.as_str()).collect::<Vec<_>>()"
    src[POLICY] = observe(src[POLICY], "let mut counts: BTreeMap",
                          '["judge_input", ' + states + ']')
    src[POLICY] = observe(src[POLICY], "if !changed.is_empty()",
                          '["A", !changed.is_empty(), changed.iter().any(|s| '
                          's.contains("new PO artifact after inventory:")), ' + states + ']')
    src[CONTEXT] = observe(src[CONTEXT], "if changed.is_empty()",
                           '["B", !changed.is_empty(), changed.iter().any(|s| '
                           's.contains("cannot re-read") && s.contains("models.json")), '
                           'decision.verdict.as_str()]')
    src[MAIN] = observe(src[MAIN], "// POG artifacts only exist after verification.",
                        '["final", decision.verdict.as_str()]')
    for path, body in src.items():
        (source / path).write_text(body)


def replay(binary, root, variant, rows, a, b):
    root.mkdir()
    gate_test_project(root)
    models = root / "models"
    models.mkdir()
    (models / "m.eventb").write_text(MODEL.replace("VALUE", "-1" if rows == "mixed" else "1"))
    (models / "models.json").write_text(json.dumps({"MODEL-001": ["m.eventb"]}))
    wrapper = root / "cvc5-observer"
    wrapper.write_text(f"#!{sys.executable}\n" + SOLVER_WRAPPER)
    wrapper.chmod(0o755)
    real = shutil.which("cvc5")
    if not real:
        raise RuntimeError("cvc5 is required")
    env = {**os.environ, "INTENTOWER_CVC5": str(wrapper), "REAL_CVC5": real,
           "DRIFT_A": str(int(a)), "DRIFT_B": str(int(b)), "DRIFT_ROWS": rows}
    run = subprocess.run([binary, "gate", "models", "--out", "out/report.json",
                          "--timeout-secs", "10"], cwd=root, env=env,
                         capture_output=True, text=True, timeout=45)
    traces = [json.loads(l.removeprefix("DRIFT_TRACE ")) for l in run.stderr.splitlines()
              if l.startswith("DRIFT_TRACE ")]
    raw = {"mixed": ["NOT_DISCHARGED", "UNKNOWN"], "good": ["SMT_DISCHARGED"] * 2,
           "undecided": ["UNKNOWN"] * 2}[rows]
    stale = ["STALE"] * len(raw)
    normal = {"mixed": "FAIL", "good": "PASS", "undecided": "INCOMPLETE"}[rows]
    after_a = stale if a else raw
    at_b = "INCOMPLETE" if a else normal
    if variant == "A_skip_counterexample":
        after_a = ["NOT_DISCHARGED", "STALE"]
        at_b = "FAIL"
    final = "INCOMPLETE" if b and variant != "B_restore_old_verdict" else at_b
    expected = [["A", a, a, raw], ["judge_input", after_a], ["B", b, b, at_b]]
    if b:
        expected.append(["judge_input", stale])
    expected.append(["final", final])
    if traces != expected:
        raise AssertionError(f"expected {expected!r}; observed {traces!r}\n{run.stderr}")
    prop = not (a or b) or final == "INCOMPLETE"
    if prop != (variant == "original"):
        raise AssertionError(f"unexpected contract result: {variant} {traces}")
    if variant == "original":
        report = json.loads((root / "out/report.json").read_text())
        assert report["gate"]["status"] == final
        assert run.returncode == {"PASS": 0, "FAIL": 1, "INCOMPLETE": 2}[final]
    return {"variant": variant, "rows": rows, "A": a, "B": b, "trace": traces,
            "final_field_satisfies_contract": prop, "cli_exit_after_observation": run.returncode}


def main():
    cases = {"original": [("good", False, False), ("mixed", False, False),
                          ("good", True, False), ("mixed", True, False),
                          ("good", False, True), ("mixed", False, True),
                          ("undecided", False, True), ("mixed", True, True)],
             "A_skip_counterexample": [("mixed", True, False)],
             "B_restore_old_verdict": [("good", False, True)]}
    records = []
    with tempfile.TemporaryDirectory(prefix="intentower-drift-replay-") as tmp:
        temp = Path(tmp)
        source = temp / "workspace"
        source.mkdir()
        for path in ["Cargo.toml", "Cargo.lock"]:
            shutil.copyfile(ROOT / path, source / path)
        shutil.copytree(ROOT / "crates", source / "crates")
        target = temp / "target"
        for variant, samples in cases.items():
            instrument(source, variant)
            subprocess.run(["cargo", "build", "--locked", "--offline", "-p", "intentower-cli",
                            "--bin", "intentower", "--target-dir", target],
                           cwd=source, check=True, timeout=300)
            for i, (rows, a, b) in enumerate(samples):
                records.append(replay(target / "debug/intentower", temp / f"{variant}-{i}",
                                      variant, rows, a, b))
    print(json.dumps({"command": "python3 -B evidence/experiments/JUDGE-DRIFT/replay.py",
                      "sources_sha256": {str(p): h for p,h in PIN.items()},
                      "mutations": {k: {"path": str(p), "before": a, "after": b}
                                    for k,(p,a,b) in MUTATIONS.items()},
                      "trace_fields": {"A": ["detected", "added_bpo_reason", "incoming_statuses"],
                                       "judge_input": ["current_statuses"],
                                       "B": ["detected", "unreadable_manifest_reason", "incoming_verdict"],
                                       "final": ["decision.verdict after finish, before reporting"]},
                      "runs": records}, indent=2))


if __name__ == "__main__":
    main()
