"""Check SPEC-006 prefix induction and replay the verdict lemma at its source boundary."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from probe import project

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
DRIFT = HERE.parent / "JUDGE-DRIFT"
DIGESTS = {
    "docs/INT-006.md": "54ee79d656ffe98415d56b69241b239953d6b06c56b9adacc890f07d542895ec",
    "docs/SPEC-006.md": "857a5b1fe0e75276c0cc3da87d60d90f2651f47afd85a13e8252d90074d42a0d",
    "evidence/experiments/JUDGE-DRIFT/proof.json": "cd5ca7aabcff5ffdd55efa0fecd0a60482b5d4bb357c65d8d88e6ccbcb3934c8",
}


def run(args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, stdout=subprocess.PIPE,
                          timeout=kwargs.pop("timeout", 20), **kwargs).stdout


def counterexample(name, declarations, violation):
    smt = "\n".join(["(set-logic QF_LIA)", *declarations,
                     f"(assert {violation})", "(check-sat)", ""])
    result = run(["cvc5", "--lang=smt2", "--tlimit=10000"], input=smt, text=True).strip()
    if result != "unsat":
        raise ValueError(f"{name}: {result}\n{smt}")
    return {"id": name, "result": result, "smt2": smt}


def count(name):
    return [f"(declare-const {name} Int)", f"(assert (>= {name} 0))"]


def induction(stage, increments, empty_increment):
    # A's filter_map collects into a new Vec. B's Vec already holds baseline reasons.
    seed = "0" if stage == "A" else "prior"
    declarations = [] if stage == "A" else count("prior")
    base = counterexample(f"{stage}.empty", declarations,
                          f"(distinct (> (+ {seed} {empty_increment}) 0) (> {seed} 0))")
    # 'equal' compares this entry's recorded digest and hash of its returned bytes.
    # It is unconstrained and unused when the read failed.
    delta = "(ite ok (ite equal {M} {D}) {E})".format(**increments)
    step = counterexample(f"{stage}.append", [
        *declarations, *count("reasons"), "(declare-const seen Bool)",
        f"(assert (= (> reasons 0) (or (> {seed} 0) seen)))",
        "(declare-const ok Bool)", "(declare-const equal Bool)",
        f"(define-fun after () Int (+ reasons {delta}))",
    ], f"(distinct (> after 0) (or (> {seed} 0) seen (not (and ok equal))))")
    return [base, step]


def signal_join():
    # A appends other reasons after the scan. B starts with other reasons.
    # Apply the two prefix invariants at their respective loop exits.
    return counterexample("downstream.trigger-pair", [
        *count("aScan"), *count("aOther"), *count("bSeed"), *count("bFinal"),
        "(declare-const aObserved Bool)", "(declare-const bObserved Bool)",
        "(assert (= (> aScan 0) aObserved))",
        "(assert (= (> bFinal 0) (or (> bSeed 0) bObserved)))",
        "(define-fun aTriggered () Bool (> (+ aScan aOther) 0))",
        "(define-fun bTriggered () Bool (> bFinal 0))",
    ], "(or (distinct aTriggered (or aObserved (> aOther 0))) "
       "(distinct bTriggered (or bObserved (> bSeed 0))))")


def main():
    for path, digest in DIGESTS.items():
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"reviewed input changed: {path}")
    compiler = run(["rustc", "--version"], text=True).strip()
    if compiler != "rustc 1.99.1 (58cf8f9c3 2026-10-13)":
        raise ValueError(f"unreviewed compiler: {compiler}")
    projection = project()
    obligations = []
    for stage in ("A", "B"):
        obligations.extend(induction(stage, projection["increments"][stage],
                                     projection["empty_increments"][stage]))
    obligations.append(signal_join())

    verdict_proof = run([sys.executable, "-B", str(DRIFT / "check.py")], timeout=480)
    if verdict_proof != (DRIFT / "proof.json").read_bytes():
        raise ValueError("JUDGE-DRIFT no longer reproduces the reviewed verdict lemma")
    print(json.dumps({
        "task": "INPUT-RECHECK", "reviewed_inputs": DIGESTS, "rustc": compiler,
        "checker_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
        "cvc5": run(["cvc5", "--version"], text=True).splitlines()[0],
        "projection": projection, "obligations": obligations,
        "reproduced_verdict_cases": ["A-only", "B-only", "both", "clear-control"],
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
