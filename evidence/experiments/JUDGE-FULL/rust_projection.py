"""Compile and evaluate the selected statements of the reviewed judge revision."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
POLICY = "crates/intentower-cli/src/gate/policy.rs"
VERIFY = "crates/intentower-cli/src/verify.rs"
SOURCE = {
    POLICY: "77059ce71b22afc65282a38eb1f331041482e47592fd522a33e0c3634042086d",
    VERIFY: "ada2c1c46cf4e5d06915053ac5611f3ec5d42982e48599db3b7127883282b08c",
}
# One-based lines in the pinned policy file, inclusive. The return at 162–172
# moves precisely these verdict and counts bindings into Decision.
SPANS = {
    "COUNT": (99, 102), "NAMED": (104, 110), "COUNTEREXAMPLES": (123, 123),
    "ALL": (150, 152), "VERDICT": (154, 160),
}


def run(args):
    return subprocess.run(args, cwd=ROOT, check=True, timeout=300,
                          text=True, stdout=subprocess.PIPE).stdout


def project():
    for path, digest in SOURCE.items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"source revision mismatch: {path}")
    lines = (ROOT / POLICY).read_text().splitlines(keepends=True)
    probe = (HERE / "projection.rs").read_text()
    for name, (first, last) in SPANS.items():
        marker = f"// JUDGE {name}\n"
        if probe.count(marker) != 1:
            raise ValueError(f"missing or ambiguous Rust insertion: {name}")
        probe = probe.replace(marker, "".join(lines[first - 1:last]))
    build = run(["cargo", "build", "--offline", "--locked", "-p", "intentower-cli",
                 "--lib", "--message-format=json"])
    artifacts = [json.loads(line) for line in build.splitlines()]

    def rlib(name):
        lib, = [Path(f) for a in artifacts if a["reason"] == "compiler-artifact"
                and a["target"]["name"] == name for f in a["filenames"] if f.endswith(".rlib")]
        return lib

    with tempfile.TemporaryDirectory(prefix="judge-full-") as tmp:
        src, exe = Path(tmp) / "probe.rs", Path(tmp) / "probe"
        src.write_text(probe)
        lib = rlib("intentower_cli")
        run(["rustc", "--edition=2024", str(src), "-L", f"dependency={lib.parent / 'deps'}",
             "--extern", f"intentower_cli={lib}", "--extern", f"serde_json={rlib('serde_json')}",
             "-o", str(exe)])
        result = json.loads(run([str(exe)]))
    return {**result, "source_sha256": SOURCE, "policy_line_spans": SPANS,
            "generated_probe_sha256": hashlib.sha256(probe.encode()).hexdigest()}


if __name__ == "__main__":
    print(json.dumps(project(), indent=2))
