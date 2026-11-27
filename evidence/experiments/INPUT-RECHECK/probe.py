"""Compile the two recorded-input rechecks and exercise them on real files."""
import hashlib
import json
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
POLICY = "crates/intentower-cli/src/gate/policy.rs"
CONTEXT = "crates/intentower-cli/src/gate_context.rs"
REVISIONS = {
    POLICY: "77059ce71b22afc65282a38eb1f331041482e47592fd522a33e0c3634042086d",
    CONTEXT: "7cbe77bf13640de8a9e791548dcd5d882f12ba1bafdba2fa5c20cc4db65bfee2",
    "crates/intentower-cli/src/gate/provenance.rs": "af6157c6bb87d8dab5164353f4342d6f20e56bcd2c57b906291064aff2ab0f79",
}
SPANS = {
    "A_READ": (POLICY, 479, 486), "A_ARTIFACTS": (POLICY, 490, 502),
    "A_COLLECT": (POLICY, 544, 563), "A_CALL": (POLICY, 403, 403),
    "A_ENUMERATE": (POLICY, 404, 424), "A_RETURN": (POLICY, 425, 453),
    "B_READ": (CONTEXT, 29, 36), "B_LOOP": (CONTEXT, 217, 226),
    "B_RETURN": (CONTEXT, 227, 250),
}
MUTANTS = {
    "A_reuse_recorded_digest": ("A_COLLECT", "provenance::sha256(&bytes)", "input.sha256.clone()"),
    "B_ignore_read_error": (
        "B_LOOP", 'Err(err) => changed.push(format!("STALE: cannot re-read {}: {err}", input.path)),',
        "Err(_) => {},",
    ),
}


def run(args):
    return subprocess.run(args, cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE,
                          timeout=120).stdout


def project_source(variant):
    fragments = {}
    for marker, (file, first, last) in SPANS.items():
        fragments[marker] = "".join((ROOT / file).read_text().splitlines(True)[first - 1:last])
    if variant in MUTANTS:
        marker, old, new = MUTANTS[variant]
        if fragments[marker].count(old) != 1:
            raise ValueError(f"non-unique mutation site: {old}")
        fragments[marker] = fragments[marker].replace(old, new)
    source = (HERE / "probe.rs").read_text()
    for marker, fragment in fragments.items():
        placeholder = f"// SOURCE {marker}\n"
        if source.count(placeholder) != 1:
            raise ValueError(f"expected one marker {marker}")
        source = source.replace(placeholder, fragment)
    return source


def build_libs():
    output = run(["cargo", "build", "--locked", "--offline", "-p", "intentower-cli", "--lib",
                  "--message-format=json"])
    artifacts = [json.loads(line) for line in output.splitlines()]
    libs = {}
    for name in ("intentower_cli", "serde_json"):
        lib, = [Path(f) for a in artifacts if a["reason"] == "compiler-artifact" and
                a["target"]["name"] == name for f in a["filenames"] if f.endswith(".rlib")]
        libs[name] = lib
    return libs


def observe(exe, observations, seed="", between="keep"):
    # SHA values are computed by an independent implementation from distinct original bytes.
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "po").mkdir()
        if seed == "A":
            (root / "po" / "additional.bpo").write_bytes(b"new artifact")
        originals = [f"original slot {i}".encode() for i in range(len(observations))]
        for i, kind in enumerate(observations):
            path = root / f"slot-{i}"
            if kind == "M":
                path.write_bytes(originals[i])
            elif kind == "D":
                path.write_bytes(b"changed:" + originals[i])
            elif kind == "X":  # exchange the two entries' contents
                path.write_bytes(originals[1 - i])
            elif kind != "E":  # E leaves this path absent
                raise ValueError(f"unknown fixture: {kind}")
        if between == "restore-first":
            (root / "original-first").write_bytes(originals[0])
        hashes = [hashlib.sha256(data).hexdigest() for data in originals]
        return json.loads(run([exe, root, str(seed == "B").lower(), between, *hashes]))


def expected(a_local, a_total, b_total):
    # Concrete fixture starts with one discharged row and both positive flags.
    return {"A_local": a_local, "A_total": a_total, "B_total": b_total,
            "A_verdict": "Incomplete" if a_total else "Pass",
            "final": "Incomplete" if a_total or b_total else "Pass"}


# Expected local counts describe this implementation; the signal in SPEC-006 is nonemptiness.
CASES = {
    # source observations, external seed, change between A/B, expected local/merged counts
    "S01": ("DMM", "", "keep", (1, 1, 1)), "S02": ("MDM", "", "keep", (1, 1, 1)),
    "S03": ("MMD", "", "keep", (1, 1, 1)), "S04": ("EMM", "", "keep", (1, 1, 1)),
    "S05": ("MEM", "", "keep", (1, 1, 1)), "S06": ("MME", "", "keep", (1, 1, 1)),
    "S07": ("", "", "keep", (0, 0, 0)),
    "S08_A": ("", "A", "keep", (0, 1, 0)), "S08_B": ("", "B", "keep", (0, 0, 1)),
    "S09": ("MMM", "", "keep", (0, 0, 0)),
    "S10_A": ("MMM", "A", "keep", (0, 1, 0)), "S10_B": ("MMM", "B", "keep", (0, 0, 1)),
    "S11": ("D", "", "restore-first", (1, 1, 0)),
    "S12": ("XX", "", "keep", (2, 2, 2)), "S13": ("ED", "", "keep", (2, 2, 2)),
    "only_B_deleted_last": ("MMM", "", "delete-last", (0, 0, 1)),
}


def project():
    for file, digest in REVISIONS.items():
        if hashlib.sha256((ROOT / file).read_bytes()).hexdigest() != digest:
            raise ValueError(f"production input changed: {file}")
    libs = build_libs()
    source_hashes, cases, controls = {}, {}, {}
    increments = {"A": {}, "B": {}}
    with TemporaryDirectory() as tmp:
        src, exe = Path(tmp) / "probe.rs", Path(tmp) / "probe"
        for variant in ("original", *MUTANTS):
            src.write_text(project_source(variant))
            source_hashes[variant] = hashlib.sha256(src.read_bytes()).hexdigest()
            run(["rustc", "--edition=2024", src, "-L", f"dependency={libs['serde_json'].parent}",
                 "--extern", f"intentower_cli={libs['intentower_cli']}",
                 "--extern", f"serde_json={libs['serde_json']}", "-o", exe])
            if variant == "original":
                for kind in "MDE":
                    actual = observe(exe, kind)
                    increments["A"][kind] = actual["A_local"]
                    increments["B"][kind] = actual["B_total"]
                for key, (obs, seed, between, counts) in CASES.items():
                    actual = observe(exe, obs, seed, between)
                    if actual != expected(*counts):
                        raise ValueError(f"{key}: got {actual}, expected {expected(*counts)}")
                    cases[key] = actual
            else:
                key = "S11" if variant == "A_reuse_recorded_digest" else "only_B_deleted_last"
                obs, seed, between, counts = CASES[key]
                actual = observe(exe, obs, seed, between)
                if actual != expected(0, 0, 0) or actual["final"] == expected(*counts)["final"]:
                    raise ValueError(f"{variant}: expected a visible missed invalidation, got {actual}")
                controls[variant] = {"case": key, "observation": actual, "required": expected(*counts)}
    empty_increments = {"A": cases["S07"]["A_local"], "B": cases["S08_B"]["B_total"] - 1}
    return {"source_sha256": REVISIONS, "spans_inclusive": SPANS, "mutations": MUTANTS,
            "probe_sha256": source_hashes, "increments": increments, "cases": cases,
            "empty_increments": empty_increments, "controls": controls}


if __name__ == "__main__":
    print(json.dumps(project(), indent=2))
