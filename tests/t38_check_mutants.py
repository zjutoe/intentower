"""Compile isolated wrong Rust implementations and run the same T38 tests.

No repository source or baseline is edited. All compiler/test output is kept
under a new --out directory. Cached Cargo artifacts provide the exact externs.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time
import tomllib


ROOT = Path(__file__).resolve().parents[1]
CRATE = ROOT / "crates/intentower-cli"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir()
    commands = []

    def run(command, label, env=None, timeout=60):
        started = time.monotonic()
        proc = subprocess.run(command, cwd=ROOT, env=env, capture_output=True,
                              text=True, timeout=timeout)
        (out / f"{label}.stdout").write_text(proc.stdout)
        (out / f"{label}.stderr").write_text(proc.stderr)
        commands.append({"command": list(map(str, command)), "label": label,
                         "exit_code": proc.returncode,
                         "seconds": time.monotonic() - started})
        (out / "commands.json").write_text(json.dumps(commands, indent=2) + "\n")
        return proc

    build = run(["cargo", "build", "--locked", "--offline", "--lib", "--bin",
                 "intentower", "--message-format=json"], "cargo-artifacts", timeout=90)
    if build.returncode:
        raise RuntimeError("unmodified build failed; no mutant is counted as caught")
    artifacts = {}
    for line in build.stdout.splitlines():
        value = json.loads(line)
        if value.get("reason") != "compiler-artifact":
            continue
        for filename in value.get("filenames", []):
            if filename.endswith(".rlib"):
                artifacts[value["target"]["name"]] = filename
    dependencies = ["clap", "serde_json", "rossi", "rossi_prove"]
    externs = [argument for name in dependencies
               for argument in ("--extern", f"{name}={artifacts[name]}")]
    link = ["-L", f"dependency={ROOT / 'target/debug/deps'}"]
    env = os.environ.copy()
    env["CARGO_MANIFEST_DIR"] = str(CRATE)
    env["CARGO_PKG_VERSION"] = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    source_hashes = {str(p.relative_to(ROOT)): digest(p)
                     for p in (CRATE / "src").rglob("*.rs")}
    test_source = CRATE / "tests/t38_gate_boundaries.rs"
    definitions = [
        ("zero-po", "gate/policy.rs", "&& !outcomes.is_empty() && all_discharged",
         "&& all_discharged", "t38_all_statuses_and_po_preconditions_have_explicit_verdicts"),
        ("version-lock", "report.rs", "expected.is_some_and(|expected| expected != line)",
         "expected.is_some_and(|_| false)", "t38_versions_match_exactly_and_keep_actual_failure_status"),
        ("baseline-precheck", "gate_context.rs", "if !problems.is_empty() {",
         "if false && !problems.is_empty() {", "t38_baseline_and_policy_preconditions_stop_before_proof"),
    ]
    results = []
    control = out / "control-tests"
    env["CARGO_BIN_EXE_intentower"] = str(ROOT / "target/debug/intentower")
    compile_control = run(["rustc", "--edition=2024", "--test", str(test_source),
                           *link, *externs, "--extern",
                           f"intentower_cli={artifacts['intentower_cli']}",
                           "-o", str(control)], "compile-control", env)
    if compile_control.returncode:
        raise RuntimeError("control test compilation failed")
    for name, relative, original, replacement, test in definitions:
        positive = run([str(control), test, "--exact", "--nocapture"], name + "-control", env)
        if positive.returncode:
            raise RuntimeError(f"unmodified control failed for {name}")
        directory = out / name
        shutil.copytree(CRATE / "src", directory / "src")
        path = directory / "src" / relative
        text = path.read_text()
        if text.count(original) != 1:
            raise RuntimeError(f"mutation anchor is not unique: {name}")
        path.write_text(text.replace(original, replacement, 1))
        library = Path(artifacts["intentower_cli"])
        if name != "baseline-precheck":
            library = directory / "libintentower_cli.rlib"
            compilation = run(["rustc", "--edition=2024", "--crate-name", "intentower_cli",
                               "--crate-type", "rlib", str(directory / "src/lib.rs"),
                               *link, *externs, "-o", str(library)], name + "-compile-library", env)
            if compilation.returncode:
                raise RuntimeError(f"mutant library compilation failed: {name}")
        binary = directory / "intentower"
        compilation = run(["rustc", "--edition=2024", "--crate-name", "intentower",
                           str(directory / "src/main.rs"), *link, *externs, "--extern",
                           f"intentower_cli={library}", "-o", str(binary)], name + "-compile-cli", env)
        if compilation.returncode:
            raise RuntimeError(f"mutant binary compilation failed: {name}")
        test_binary = directory / "t38-tests"
        env["CARGO_BIN_EXE_intentower"] = str(binary)
        compilation = run(["rustc", "--edition=2024", "--test", str(test_source),
                           *link, *externs, "--extern", f"intentower_cli={library}",
                           "-o", str(test_binary)], name + "-compile-tests", env)
        if compilation.returncode:
            raise RuntimeError(f"mutant test compilation failed: {name}")
        negative = run([str(test_binary), test, "--exact", "--nocapture"], name + "-negative", env)
        caught = negative.returncode == 101 and f"test {test} ... FAILED" in negative.stdout
        results.append({"mutation": name, "source_path": relative,
                        "before": original, "after": replacement,
                        "mutated_source_sha256": digest(path), "test": test,
                        "control_exit_code": positive.returncode,
                        "mutant_exit_code": negative.returncode, "caught": caught})
        (out / "results.json").write_text(json.dumps({"source_hashes": source_hashes,
            "test_source_sha256": digest(test_source), "results": results,
            "all_caught": len(results) == 3 and all(r["caught"] for r in results),
            "proof_obligations": "not_applicable; source tests only"}, indent=2) + "\n")
        if not caught:
            raise RuntimeError(f"mutant not caught by the intended assertion: {name}")
    if any(digest(ROOT / p) != value for p, value in source_hashes.items()):
        raise RuntimeError("repository sources changed during mutation checks")
    print("Three isolated Rust mutants rejected; all matching original controls passed")


if __name__ == "__main__":
    main()
