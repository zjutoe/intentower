"""Discharge SPEC-004's prefix induction and the Rust decision table in QF_LIA."""
import hashlib
import itertools
import json
from pathlib import Path
import subprocess

from rust_projection import project

# Independent SPEC-004 mapping, ordered as the two M1 outcome classes then the six pending classes.
STATES = (
    ("SmtDischarged", "SMT_DISCHARGED"), ("NotDischarged", "NOT_DISCHARGED"),
    ("Unknown", "UNKNOWN"), ("Timeout", "TIMEOUT"), ("Unsupported", "UNSUPPORTED"),
    ("ToolError", "TOOL_ERROR"), ("Stale", "STALE"), ("Missing", "MISSING"),
)
REF = [f"expected_{s}" for _, s in STATES]
COUNTS = [f"count_{s}" for _, s in STATES]
FLAGS = ["has_counterexample", "build_ok", "inventory_complete", "empty", "all_discharged"]
VALUES = {"PASS": 0, "FAIL": 1, "INCOMPLETE": 2}


def smt_bool(value):
    return "true" if value else "false"


def conjunction(terms):
    return "(and " + " ".join(terms) + ")"


def invariant(ref, counts, size, matches, all_d):
    return conjunction([
        *(f"(<= 0 {x})" for x in ref),
        *(f"(= {c} {x})" for c, x in zip(counts, ref, strict=True)),
        f"(= {size} (+ {' '.join(ref)}))",
        f"(= {matches} {ref[1]})", f"(= {all_d} (= {ref[0]} {size}))",
    ])


def query(name, declarations, assumptions, goal, want="unsat"):
    # SAT controls search for a reachable premise or a deliberate violation.
    lines = ["(set-logic QF_LIA)", *(f"(declare-const {n} {t})" for n, t in declarations),
             *(f"(assert {p})" for p in assumptions), f"(assert (not {goal}))", "(check-sat)"]
    script = "\n".join(lines) + "\n"
    run = subprocess.run(["cvc5", "--lang=smt2", "--tlimit=10000"], input=script,
                         text=True, capture_output=True, check=True, timeout=15)
    if run.stdout.strip() != want:
        raise RuntimeError(f"{name}: expected {want}, got {run.stdout!r}\n{script}")
    return {"id": name, "result": want, "smt2": script}


def main():
    obs = project()
    statuses = {r["variant"]: r for r in obs["statuses"]}
    if len(obs["statuses"]) != 8 or set(statuses) != {v for v, _ in STATES}:
        raise ValueError("status domain differs from SPEC-004")
    for v, k in STATES:
        if statuses[v]["status_key"] != k or statuses[v]["count_key"] not in dict(STATES).values():
            raise ValueError(f"unknown report key for {v}")

    zero = ["0"] * len(STATES)
    empty = obs["empty_observations"]
    if empty["counts"] or empty["has_counterexample"]:
        raise ValueError("unexpected bucket or matched row in the initial state")
    results = [query("prefix.empty", [], [], invariant(zero, zero, "0", "0",
                                                      smt_bool(empty["all_discharged"])))]
    variables = [(v, "Int") for v in REF + COUNTS + ["n", "length", "matches"]]
    variables.append(("all_d", "Bool"))
    maximum = str(obs["usize_max"])
    before = [invariant(REF, COUNTS, "n", "matches", "all_d"), "(< n length)",
              f"(<= length {maximum})"]
    for variant, key in STATES:
        row = statuses[variant]
        ref = [f"(+ {n} {int(key == k)})" for n, (_, k) in zip(REF, STATES, strict=True)]
        counts = [f"(+ {n} {int(row['count_key'] == k)})"
                  for n, (_, k) in zip(COUNTS, STATES, strict=True)]
        matches = f"(+ matches {int(row['has_counterexample'])})"
        all_d = f"(and all_d {smt_bool(row['all_discharged'])})"
        step = invariant(ref, counts, "(+ n 1)", matches, all_d)
        safe = conjunction([f"(<= {x} {maximum})" for x in [*counts, matches, "(+ n 1)"]])
        results.append(query("prefix.append." + variant, variables, before,
                             conjunction([step, safe])))

    # The compiled decision expression has five Boolean observations. Evaluate its entire
    # truth table on the observations implied by the finished prefix invariant.
    branches = {tuple(r[k] for k in FLAGS): VALUES[r["verdict"]] for r in obs["branches"]}
    if len(obs["branches"]) != 32 or branches.keys() != set(itertools.product((False, True), repeat=5)):
        raise ValueError("incomplete Rust branch table")
    facts = ["(> matches 0)", "build", "complete", "(= n 0)", "all_d"]
    invalid = []
    for flags, decision in branches.items():
        at_row = conjunction([f"(= {term} {smt_bool(flag)})" for term, flag in zip(facts, flags, strict=True)])
        invalid.append(f"(and {at_row} (distinct {decision} spec))")
    spec = f"(ite (> {REF[1]} 0) 1 (ite (and build complete (> n 0) (= {REF[0]} n)) 0 2))"
    final_vars = variables + [("build", "Bool"), ("complete", "Bool"), ("spec", "Int")]
    finals = [invariant(REF, COUNTS, "n", "matches", "all_d"), f"(= spec {spec})"]
    results.append(query("judge.verdict", final_vars, finals, "(not (or " + " ".join(invalid) + "))"))

    # Check the step domain is inhabited even at the last representable increment.
    controls = [query("last_increment_reachable", variables, before + [f"(= length {maximum})",
                      "(= (+ n 1) length)"], "false", "sat")]
    # Lost unresolved rows violate the invariant already at the first position.
    missing = [f"(+ {x} {int(i == 7)})" for i, x in enumerate(REF)]
    controls.append(query("omitted_missing_detected", variables, before + ["(= n 0)"],
                          invariant(missing, COUNTS, "(+ n 1)", "matches", "false"), "sat"))
    print(json.dumps({"projection": obs, "induction_sha256": hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                      "solver": subprocess.check_output(["cvc5", "--version"], text=True, timeout=10).splitlines()[0],
                      "proof_obligations": results, "controls": controls}, indent=2))


if __name__ == "__main__":
    main()
