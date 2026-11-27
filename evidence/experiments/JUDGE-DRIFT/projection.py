"""Compile the production post-detection branches and observe their finite controls."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
POLICY = "crates/intentower-cli/src/gate/policy.rs"
CONTEXT = "crates/intentower-cli/src/gate_context.rs"
REVISIONS = {
    POLICY: "77059ce71b22afc65282a38eb1f331041482e47592fd522a33e0c3634042086d",
    CONTEXT: "7cbe77bf13640de8a9e791548dcd5d882f12ba1bafdba2fa5c20cc4db65bfee2",
    "crates/intentower-cli/src/gate/inventory.rs": "f12239cdd0ace5d5bea72f09bc2b154d28726cad55fb09a2cef4248dddd0a604",
    "crates/intentower-cli/src/main.rs": "85c734040b45cc909060eb3067c97c55442e76baad1f22557ffc7cdba9b9080a",
    "crates/intentower-cli/src/verify.rs": "ada2c1c46cf4e5d06915053ac5611f3ec5d42982e48599db3b7127883282b08c",
}
SPANS = {"A": (POLICY, 425, 453), "B": (CONTEXT, 227, 250)}
MUTATIONS = {
    "skip_counterexample": ("A", "            outcome.mark_stale(&reason);",
                            "            if outcome.status != Status::NotDischarged { outcome.mark_stale(&reason); }"),
    "old_verdict": ("B", "        stale.reasons.extend(changed);",
                    "        stale.reasons.extend(changed);\n        stale.verdict = decision.verdict;"),
}


def run(args):
    return subprocess.run(args, check=True, stdout=subprocess.PIPE, text=True,
                          cwd=ROOT, timeout=300).stdout


def replace_once(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"expected a unique source site: {before!r}")
    return text.replace(before, after)


def project():
    for path, expected in REVISIONS.items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != expected:
            raise ValueError(f"production source changed: {path}")
    fragments = {}
    for stage, (file, first, last) in SPANS.items():
        fragments[stage] = "".join((ROOT / file).read_text().splitlines(True)[first - 1:last])

    build = run(["cargo", "build", "--locked", "--offline", "-p", "intentower-cli", "--lib", "--message-format=json"])
    artifacts = [json.loads(line) for line in build.splitlines()]

    def rlib(target):
        lib, = [Path(f) for a in artifacts if a["reason"] == "compiler-artifact" and a["target"]["name"] == target
                for f in a["filenames"] if f.endswith(".rlib")]
        return lib

    lib = rlib("intentower_cli")
    variants, hashes = {}, {}
    with tempfile.TemporaryDirectory(prefix="judge-drift-projection-") as tmp:
        src, exe = Path(tmp) / "probe.rs", Path(tmp) / "probe"
        for variant in ["original", *MUTATIONS]:
            parts = fragments.copy()
            if variant in MUTATIONS:
                stage, before, after = MUTATIONS[variant]
                parts[stage] = replace_once(parts[stage], before, after)
            code = (HERE / "projection.rs").read_text()
            for stage, part in parts.items():
                code = replace_once(code, f"    // DRIFT {stage}\n", part)
            src.write_text(code)
            hashes[variant] = hashlib.sha256(src.read_bytes()).hexdigest()
            run(["rustc", "--edition=2024", str(src), "-L", f"dependency={lib.parent / 'deps'}",
                 "--extern", f"intentower_cli={lib}", "--extern", f"serde_json={rlib('serde_json')}",
                 "-o", str(exe)])
            variants[variant] = json.loads(run([str(exe)]))

    return {"variants": variants, "source_sha256": REVISIONS, "spans_inclusive": SPANS,
            "mutations": MUTATIONS, "generated_probe_sha256": hashes}


if __name__ == "__main__":
    print(json.dumps(project(), indent=2))
