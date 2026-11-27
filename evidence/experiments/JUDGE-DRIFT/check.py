"""Check SPEC-005 on the two compiled post-detection projections."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from projection import project

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FULL = HERE.parent / "JUDGE-FULL"
STATES = ("SmtDischarged", "NotDischarged", "Unknown", "Timeout", "Unsupported",
          "ToolError", "Stale", "Missing")
INPUT = [f"num_{s}" for s in STATES]
STALE = STATES.index("Stale")
EXPECTED_DIGESTS = {
    "docs/INT-005.md": "0bacfc2af944286c3f4a029ed9e5d029dcdbfa34ed90b012388f863ce85c0018",
    "docs/SPEC-005.md": "721912e3c604349cc07a40550d87bf1f1ceb0bb593f65fc0dce7bf2892717375",
    "crates/intentower-cli/src/main.rs": "85c734040b45cc909060eb3067c97c55442e76baad1f22557ffc7cdba9b9080a",
    "crates/intentower-cli/src/gate/inventory.rs": "f12239cdd0ace5d5bea72f09bc2b154d28726cad55fb09a2cef4248dddd0a604",
    "models/gate/m1.eventb": "1386183165704426ceabdb6115eab98a28da044887ef5163ab5f8924dbd288f8",
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def total(terms):
    if len(terms) == 1:
        return terms[0]
    return "(+ " + " ".join(terms) + ")" if terms else "0"


def after(counts, rows):
    """Image of an arbitrary histogram under a pointwise status transformation."""
    return [total([n for s, n in zip(STATES, counts, strict=True) if rows[s] == target])
            for target in STATES]


def append(counts, status):
    return [f"(+ {n} (ite (= {status} {i}) 1 0))" for i, n in enumerate(counts)]


def matrix(stage, triggered):
    branch = stage["detected" if triggered else "clear"]
    rows = branch["rows"]
    if set(rows) != set(STATES) or not set(rows.values()) <= set(STATES):
        raise ValueError("status transition is not total")
    if branch["returns"] not in {"rejudged", "incoming"}:
        raise ValueError("unrecognized verdict source")
    return rows, branch["returns"]


def cell(prefix, values):
    return [f"(define-fun {prefix}{i} () Int {v})" for i, v in enumerate(values)]


def bucket_names(prefix):
    return [f"{prefix}{i}" for i in range(len(STATES))]


def query(name, lines, violation, expected="unsat"):
    text = "\n".join(["(set-logic QF_LIA)", *lines, f"(assert {violation})", "(check-sat)"]) + "\n"
    run = subprocess.run(["cvc5", "--lang=smt2", "--tlimit=10000"], input=text,
                         text=True, capture_output=True, timeout=15, check=True)
    actual = run.stdout.strip()
    if actual != expected:
        raise ValueError(f"{name}: expected {expected}, got {actual}\n{text}")
    return {"id": name, "result": actual, "smt2": text}


def histogram_declarations():
    return [line for x in INPUT for line in (f"(declare-const {x} Int)", f"(assert (>= {x} 0))")]


def step_image(name, stage):
    # Prefix induction. Include the identity transition on the no-detection branch.
    lines = histogram_declarations() + ["(declare-const detected Bool)", "(declare-const slot Int)",
                                        "(assert (and (<= 0 slot) (< slot 8)))"]
    for triggered, label in [(False, "keep"), (True, "mark")]:
        rows, _ = matrix(stage, triggered)
        index = str(STATES.index(rows[STATES[-1]]))
        for i in reversed(range(len(STATES) - 1)):
            index = f"(ite (= slot {i}) {STATES.index(rows[STATES[i]])} {index})"
        lines.append(f"(define-fun {label} () Int {index})")
    lines.append("(define-fun updated () Int (ite detected mark keep))")
    # The invariant is input counts on clear, or all processed positions in the stale bucket.
    def invariant_counts(counts):
        return [f"(ite detected {total(counts) if i == STALE else '0'} {x})"
                for i, x in enumerate(counts)]
    before = invariant_counts(INPUT)
    got = append(before, "updated")
    want = invariant_counts(append(INPUT, "slot"))
    difference = "(or " + " ".join(f"(distinct {x} {y})" for x, y in zip(got, want, strict=True)) + ")"
    return query(name, lines, difference)


def judge(counts, build, complete):
    # Pure Rust classification lemma from JUDGE-FULL prefix.* and judge.verdict.
    n = total(counts)
    return f"(ite (> {counts[1]} 0) 1 (ite (and {build} {complete} (> {n} 0) (= {counts[0]} {n})) 0 2))"


def compose(name, variant, a, b, witness=None):
    lines = histogram_declarations()
    for flag in ["buildA", "completeA", "buildB", "completeB"]:
        lines.append(f"(declare-const {flag} Bool)")
    a_rows, source_a = matrix(variant["A"], a)
    b_rows, source_b = matrix(variant["B"], b)
    if source_a != "rejudged":
        raise ValueError("no A-stage judge result")
    lines += cell("a", after(INPUT, a_rows))
    lines += cell("b", after(bucket_names("a"), b_rows))
    lines.append(f"(define-fun aVerdict () Int {judge(bucket_names('a'), 'buildA', 'completeA')})")
    lines.append(f"(define-fun rejudged () Int {judge(bucket_names('b'), 'buildB', 'completeB')})")
    # B also receives decisions from early returns before the A loop. For B-only
    # positive checks, allow *any* incoming verdict as well as any histogram.
    incoming = "aVerdict"
    if b and not a and witness is None:
        lines += ["(declare-const incoming Int)", "(assert (and (<= 0 incoming) (<= incoming 2)))"]
        incoming = "incoming"
    final = incoming if source_b == "incoming" else "rejudged"
    if witness is not None:
        for s, x in zip(STATES, INPUT, strict=True):
            lines.append(f"(assert (= {x} {witness.count(s)}))")
        lines.append("(assert (and buildA completeA buildB completeB))")
    expected_verdict = "2" if a or b else judge(INPUT, "buildA", "completeA")
    return query(name, lines, f"(distinct {final} {expected_verdict})",
                 "sat" if witness is not None else "unsat")


def main():
    for file, expected in EXPECTED_DIGESTS.items():
        if digest((ROOT / file).read_bytes()) != expected:
            raise ValueError(f"reviewed input changed: {file}")
    # Recompute the historical pure judge lemmas; keep the trusted-context model
    # equivalence theorem out of the assumptions.
    previous = subprocess.run([sys.executable, "-B", str(FULL / "induction.py")], cwd=ROOT,
                              stdout=subprocess.PIPE, check=True, timeout=360).stdout
    if previous != (FULL / "source.json").read_bytes():
        raise ValueError("pure judge proof differs from reviewed JUDGE-FULL evidence")
    projection = project()
    versions = projection["variants"]
    original = versions["original"]
    base_checks = []
    zero = ["0"] * len(STATES)
    for stage in ("A", "B"):
        for triggered in (False, True):
            rows, _ = matrix(original[stage], triggered)
            base_checks.extend(f"(distinct {v} 0)" for v in after(zero, rows))
    obligations = [query("empty-prefix", [], "(or " + " ".join(base_checks) + ")")]
    for stage in ("A", "B"):
        obligations.append(step_image(f"{stage}-prefix-step", original[stage]))
    for a, b, label in [(True, False, "A-only"), (False, True, "B-only"),
                        (True, True, "both"), (False, False, "clear-control")]:
        obligations.append(compose(label, original, a, b))
    controls = [
        compose("skip-counterexample", versions["skip_counterexample"], True, False,
                witness=["NotDischarged", "Unknown"]),
        compose("old-verdict", versions["old_verdict"], False, True, witness=["SmtDischarged"]),
    ]
    print(json.dumps({"task": "JUDGE-DRIFT", "reviewed_inputs": EXPECTED_DIGESTS,
                      "judge_full_source_sha256": digest(previous), "projection": projection,
                      "checker_sha256": digest(Path(__file__).read_bytes()),
                      "cvc5": subprocess.check_output(["cvc5", "--version"], timeout=10, text=True).splitlines()[0],
                      "obligations": obligations, "mutant_controls": controls}, indent=2))


if __name__ == "__main__":
    main()
