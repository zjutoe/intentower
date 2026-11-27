#!/usr/bin/env python3
"""C-02 bounded, serial measurement; no production or approval writes."""
import collections
import datetime
import hashlib
import importlib.metadata
import json
import math
import os
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import sys
import tempfile
import time

import jsonschema

BASE = Path(__file__).resolve().parent
REPO = BASE.parents[2]


def read(path):
    return json.loads(Path(path).read_text())


def write(path, value):
    Path(path).write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def quantiles(values):
    ordered = sorted(values)
    if not ordered:
        return {"n": 0, "p50": None, "p95": None, "min": None, "max": None}
    return {"n": len(ordered), "p50": ordered[math.ceil(.5 * len(ordered)) - 1],
            "p95": ordered[math.ceil(.95 * len(ordered)) - 1],
            "min": ordered[0], "max": ordered[-1]}


def schedule(protocol):
    cases = protocol["cases"]
    slots = [("first_observed", 0, case) for case in cases]
    for repetition in range(1, protocol["repetitions"]["subsequent_per_case"] + 1):
        offset = (repetition - 1) % len(cases)
        slots.extend(("repeated", repetition, case) for case in cases[offset:] + cases[:offset])
    return [{"slot": n, "phase": phase, "repetition": repetition, "case": case["id"]}
            for n, (phase, repetition, case) in enumerate(slots, 1)]


def run_command(argv, folder, deadline, grace):
    """Pipe EOF observes exit without wait(timeout) polling; persist logs after timing."""
    started_at, load = now(), os.getloadavg()
    started = time.monotonic_ns()
    timed_out, launch_error, returncode, cleanup_error = False, None, None, None
    stdout, stderr = b"", b""
    try:
        process = subprocess.Popen(argv, cwd=REPO, stdout=subprocess.PIPE, stderr=subprocess.PIPE, start_new_session=True)
    except OSError as exc:
        launch_error = str(exc)
    else:
        try:
            stdout, stderr = process.communicate(timeout=deadline)
        except subprocess.TimeoutExpired:
            timed_out = True
            for sig in [signal.SIGTERM, signal.SIGKILL]:
                try:
                    os.killpg(process.pid, sig)
                except ProcessLookupError:
                    pass
                try:
                    stdout, stderr = process.communicate(timeout=grace)
                    break
                except subprocess.TimeoutExpired as exc:
                    stdout, stderr = exc.output or b"", exc.stderr or b""
                    continue
            else:
                cleanup_error = "Process pipes did not close after SIGKILL; stop campaign"
        returncode = process.returncode
    wall_ns = time.monotonic_ns() - started
    (folder / "stdout.txt").write_bytes(stdout)
    (folder / "stderr.txt").write_bytes(stderr)
    return {"command": argv, "cwd": str(REPO), "started_at_utc": started_at,
            "wall_ns": wall_ns, "wall_seconds": wall_ns / 1e9, "exit_code": returncode,
            "outer_timeout": timed_out, "right_censored": timed_out,
            "launch_error": launch_error, "cleanup_error": cleanup_error, "loadavg_before": list(load),
            "stdout_sha256": sha(folder / "stdout.txt"), "stderr_sha256": sha(folder / "stderr.txt")}


def expected_match(case, info, invocation, signature_matches):
    return bool(info.get("valid") and info.get("build_ok") and not invocation["outer_timeout"]
                and invocation["launch_error"] is None and signature_matches
                and invocation["exit_code"] == case["exit_code"]
                and info["gate"] == case["gate"] and info["counts"] == case["counts"])


def tracked(*paths):
    raw = subprocess.check_output(["git", "ls-files", "-z", "--", *paths], cwd=REPO)
    return [Path(p.decode()) for p in raw.split(b"\0") if p]


def fingerprint(paths):
    return {str(p): sha(REPO / p) for p in sorted(set(paths))}


def differences(hashes):
    changed = []
    for path, expected in hashes.items():
        try:
            actual = sha(REPO / path)
        except OSError as exc:
            changed.append(f"{path}: {type(exc).__name__}: {exc}")
        else:
            if actual != expected:
                changed.append(path)
    return changed


def host():
    cpu = next((line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                if line.startswith("model name")), "not_available")
    mem = next(line for line in Path("/proc/meminfo").read_text().splitlines() if line.startswith("MemTotal:"))
    cgroups = {p: Path(p).read_text().strip() if Path(p).is_file() else None
               for p in ["/sys/fs/cgroup/cpu.max", "/sys/fs/cgroup/memory.max"]}
    return {"system": platform.system(), "kernel": platform.release(), "machine": platform.machine(),
            "cpu_model": cpu, "logical_cpus": os.cpu_count(), "cpu_affinity": sorted(os.sched_getaffinity(0)),
            "memory_total": mem, "cgroups": cgroups, "loadavg": list(os.getloadavg()),
            "python": platform.python_version(), "jsonschema": importlib.metadata.version("jsonschema"),
            "no_exclusive_host_or_cache_control": True}


def prepare():
    assert not (BASE / "input-state.json").exists(), "Preparation already exists; do not overwrite"
    records = []
    for argv in [["cargo", "build", "--locked", "--offline"], ["./target/debug/intentower", "baseline"],
                 ["./target/debug/intentower", "--version"], ["rossi", "--version"], ["cvc5", "--version"],
                 ["cargo", "--version"], ["rustc", "--version"]]:
        result = subprocess.run(argv, cwd=REPO, capture_output=True, text=True, timeout=120)
        records.append({"command": argv, "exit_code": result.returncode,
                        "stdout": result.stdout, "stderr": result.stderr})
        write(BASE / "preflight.json", {"created_at_utc": now(), "commands": records})
        assert result.returncode == 0, records[-1]
    snapshot_paths = tracked("approvals", "project.json", "models/counter", "models/gate", "schemas/report.schema.json",
                             "AGENTS.md", "Intentower_Phase1_Research_Development_Plan.md", "docs/INT-001.md",
                             "docs/INT-003.md", "docs/SPEC-001.md", "docs/SPEC-003.md", "docs/phase1-closeout.md")
    sources = tracked("crates", "Cargo.toml", "Cargo.lock", ".cargo")
    guards = fingerprint(snapshot_paths + sources)
    for path in snapshot_paths:
        target = BASE / "inputs" / path
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(REPO / path, target)
    prior = [p.relative_to(REPO) for name in ["C-01", "C-01-v2"]
             for p in (REPO / "evidence/experiments" / name).rglob("*") if p.is_file()]
    prior += [Path("tasks") / name for name in ["TASK-C-01.md", "C-01-results.json", "TASK-C-01-V2.md", "C-01-V2-results.json"]]
    tools = {name: str(Path(shutil.which(name)).resolve()) for name in ["rossi", "cvc5"]}
    tools.update(intentower=str(REPO / "target/debug/intentower"), python=str(Path(sys.executable).resolve()))
    write(BASE / "input-state.json", {"task_id": "C-02", "captured_at_utc": now(),
          "commit": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=REPO, text=True).strip(),
          "build_profile": "debug; cargo build --locked --offline", "repository_hashes": guards,
          "snapshot_paths": [str(p) for p in snapshot_paths], "prior_work_sha256": fingerprint(prior),
          "executables": tools, "executable_sha256": {p: sha(p) for p in tools.values()},
          "environment": host(), "runtime_root": tempfile.mkdtemp(prefix="intentower-c02-"),
          "note": "Executable fingerprints do not fingerprint all shared libraries/OS state; caches and load uncontrolled."})
    print("Prepared source/input/tool fingerprints and original input snapshots", flush=True)


def inspect_report(folder, case, state, invocation):
    path = folder / "report.json"
    info = {"valid": False, "gate": None, "counts": {}, "po_total": None, "errors": [], "inputs": []}
    if not path.is_file():
        info["errors"].append("missing_report")
        return info
    info["report_sha256"] = sha(path)
    try:
        report = read(path)
        jsonschema.Draft202012Validator(read(REPO / "schemas/report.schema.json")).validate(report)
        obligations = report["obligations"]
        info.update(gate=report["gate"]["status"], po_total=report["po_total"], build_ok=report["build_ok"],
                    counts=dict(collections.Counter(p["status"] for p in obligations)))
        if info["gate"] == "PASS" and (not report["build_ok"] or any(p["status"] != "SMT_DISCHARGED" for p in obligations)):
            info["errors"].append("pass_with_unproved_or_unbuilt_model")
        if info["gate"] == "FAIL" and not info["counts"].get("NOT_DISCHARGED"):
            info["errors"].append("fail_without_counterexample")
        if report["po_total"] != len(obligations) or not obligations:
            info["errors"].append("zero_or_count_mismatch")
        if len({p["id"] for p in obligations}) != len(obligations):
            info["errors"].append("duplicate_po_id")
        if report["model_id"] != case["model_id"]:
            info["errors"].append("wrong_model_id")
        if report["tools"] != read(REPO / "project.json")["expected_tool_versions"]:
            info["errors"].append("tool_version_mismatch")
        if invocation["exit_code"] != {"PASS": 0, "FAIL": 1, "INCOMPLETE": 2}[info["gate"]]:
            info["errors"].append("exit_gate_mismatch")
        signature = sorted((p["id"], p["kind"], p["status"]) for p in obligations)
        info["po_signature_sha256"] = hashlib.sha256(json.dumps(signature).encode()).hexdigest()
        for item in report["inputs"]:
            original = Path(item["path"]).resolve()
            if original.is_relative_to(folder):
                archived = BASE / "runs" / folder.name / original.relative_to(folder)
            elif original.is_relative_to(REPO) and str(original.relative_to(REPO)) in state["snapshot_paths"]:
                archived = BASE / "inputs" / original.relative_to(REPO)
                if sha(archived) != item["sha256"]:
                    info["errors"].append("frozen_input_hash_mismatch:" + item["path"])
            else:
                info["errors"].append("unexpected_input_path:" + item["path"])
                continue
            if sha(original) != item["sha256"]:
                info["errors"].append("input_hash_mismatch:" + item["path"])
            info["inputs"].append({"original": item["path"], "archived": str(archived.relative_to(REPO)),
                                   "sha256": item["sha256"], "role": item["role"]})
    except (OSError, ValueError, KeyError, TypeError, jsonschema.ValidationError) as exc:
        info["errors"].append(type(exc).__name__ + ":" + str(exc))
    info["valid"] = not info["errors"] and not invocation["outer_timeout"] and invocation["launch_error"] is None
    return info


def run():
    protocol, state, freeze = read(BASE / "protocol.json"), read(BASE / "input-state.json"), read(BASE / "freeze.json")
    assert not (BASE / "campaign.json").exists(), "No replacement campaign allowed"
    assert not differences(freeze["sha256"]), "Pre-execution freeze mismatch"
    assert not differences(state["repository_hashes"]), "Pre-execution input drift"
    assert all(sha(p) == h for p, h in state["executable_sha256"].items()), "Executable drift"
    cases = {c["id"]: c for c in protocol["cases"]}
    campaign = {"task_id": "C-02", "started_at_utc": now(), "schedule": schedule(protocol), "attempts": [],
                "not_attempted": [], "stop_reason": None, "freeze_sha256": sha(BASE / "freeze.json"),
                "protocol_used": protocol, "protocol_used_sha256": sha(BASE / "protocol.json")}
    write(BASE / "campaign.json", campaign)
    started, signatures = time.monotonic(), {}
    try:
        for slot in campaign["schedule"]:
            if time.monotonic() - started >= protocol["limits"]["campaign_budget_seconds"]:
                campaign["stop_reason"] = "campaign_budget_before_next_command"
                break
            drift = differences(state["repository_hashes"]) + differences(freeze["sha256"])
            if drift:
                campaign["stop_reason"] = "input_drift:" + ",".join(drift)
                break
            case = cases[slot["case"]]
            folder = Path(state["runtime_root"]) / "runs" / f'{slot["slot"]:03d}-{case["id"]}'
            folder.mkdir(parents=True, exist_ok=False)
            argv = [state["executables"]["intentower"], "gate", str(REPO / case["directory"]),
                    "--model-id", case["model_id"], "--policy", str(REPO / "project.json"),
                    "--timeout-secs", str(protocol["limits"]["tool_timeout_seconds"]), "--out", str(folder / "report.json")]
            record = dict(slot, command=argv, invocation_state="starting", wall_seconds=None,
                          exit_code=None, outer_timeout=False, launch_error="invocation_not_returned",
                          runtime_path=str(folder), archive_status="pending",
                          archive=str((BASE / "runs" / folder.name).relative_to(REPO)))
            campaign["attempts"].append(record)
            write(BASE / "campaign.json", campaign)
            invocation = run_command(argv, folder, protocol["limits"]["outer_timeout_seconds"],
                                     protocol["limits"]["termination_grace_seconds"])
            record.update(invocation, invocation_state="returned")
            write(BASE / "campaign.json", campaign)  # Preserve a completed command even if validation fails.
            info = inspect_report(folder, case, state, invocation)
            signature = info.get("po_signature_sha256")
            same = case["id"] not in signatures or signatures[case["id"]] == signature
            record.update(report=info, po_signature_matches_reference=same,
                          expected_outcome=expected_match(case, info, invocation, same))
            if record["expected_outcome"] and case["id"] not in signatures:
                signatures[case["id"]] = signature
            try:
                shutil.copytree(folder, BASE / "runs" / folder.name)
                for item in info["inputs"]:
                    if sha(REPO / item["archived"]) != item["sha256"]:
                        raise OSError("Archived report input does not match observed hash: " + item["archived"])
                for filename, key in [("stdout.txt", "stdout_sha256"), ("stderr.txt", "stderr_sha256")]:
                    if sha(REPO / record["archive"] / filename) != invocation[key]:
                        raise OSError("Archived command log hash mismatch: " + filename)
                if "report_sha256" in info and sha(REPO / record["archive"] / "report.json") != info["report_sha256"]:
                    raise OSError("Archived report hash mismatch")
            except OSError as exc:
                record.update(archive_status="failed", archive_error=str(exc))
                raise
            record["archive_status"] = "complete"
            write(BASE / "campaign.json", campaign)
            print(f'{slot["slot"]}/105 {case["id"]} {invocation["wall_seconds"]:.3f}s exit={invocation["exit_code"]} expected={record["expected_outcome"]}', flush=True)
            if invocation["cleanup_error"]:
                campaign["stop_reason"] = "cleanup_failure:" + invocation["cleanup_error"]
                break
    except Exception as exc:
        campaign["stop_reason"] = "harness_exception:" + repr(exc)
    finally:
        completed = {r["slot"] for r in campaign["attempts"]}
        campaign["not_attempted"] = [dict(s, reason=campaign["stop_reason"]) for s in campaign["schedule"] if s["slot"] not in completed]
        campaign["ended_at_utc"], campaign["elapsed_seconds"] = now(), time.monotonic() - started
        campaign["repository_drift_at_end"] = differences(state["repository_hashes"])
        campaign["executable_drift_at_end"] = differences(state["executable_sha256"])
        campaign["freeze_drift_at_end"] = differences(freeze["sha256"])
        campaign["freeze_drift_at_end"] += differences({str(BASE / "freeze.json"): campaign["freeze_sha256"]})
        campaign["prior_workspace_drift_at_end"] = differences(state["prior_work_sha256"])
        try:
            campaign["host_at_end"] = host()
        except OSError as exc:
            campaign["host_at_end"] = {"observation_error": str(exc)}
        campaign["fixed_input_environment_intact"] = not (campaign["repository_drift_at_end"] or campaign["executable_drift_at_end"] or campaign["freeze_drift_at_end"])
        write(BASE / "campaign.json", campaign)
    summarize()
    if campaign["stop_reason"]:
        raise SystemExit(2)


def summarize():
    campaign = read(BASE / "campaign.json")
    protocol = campaign["protocol_used"]  # Never re-interpret collected data using a changed protocol file.
    result = {"task_id": "C-02", "campaign_sha256": sha(BASE / "campaign.json"), "groups": [],
              "attempted": len(campaign["attempts"]), "not_attempted": len(campaign["not_attempted"]),
              "fixed_input_environment_intact": campaign["fixed_input_environment_intact"],
              "quantile_method": "nearest_rank; no interpolation", "scope": protocol["limits_of_conclusion"]}
    for case in protocol["cases"]:
        for phase in ["first_observed", "repeated"]:
            rows = [r for r in campaign["attempts"] if r["case"] == case["id"] and r["phase"] == phase]
            valid = [r for r in rows if r.get("report", {}).get("valid")]
            samples = collections.defaultdict(list)
            counts = collections.Counter()
            missing_po_samples = []
            for row in valid:
                counts.update(row["report"]["counts"])
                try:
                    if row.get("archive_status") != "complete":
                        raise OSError("Archive not complete: " + row.get("archive_status", "unknown"))
                    path = REPO / row["archive"] / "report.json"
                    if sha(path) != row["report"]["report_sha256"]:
                        raise OSError("Archived report hash mismatch")
                    report = read(path)
                except (OSError, ValueError) as exc:
                    missing_po_samples.append({"slot": row["slot"], "reason": str(exc)})
                    continue
                for po in report["obligations"]:
                    samples[po["status"]].append(po["elapsed_ms"])
            walls = [r["wall_seconds"] for r in rows if r["wall_seconds"] is not None]
            group = {"case": case["id"], "model_id": case["model_id"], "phase": phase,
                     "planned": 1 if phase == "first_observed" else 20, "attempted": len(rows),
                     "valid_reports": len(valid), "expected_outcomes": sum(r.get("expected_outcome", False) for r in rows),
                     "pass_count": sum(r["report"]["gate"] == "PASS" for r in valid),
                     "gate_counts": dict(collections.Counter(r.get("report", {}).get("gate") or "NO_VALID_GATE_FIELD" for r in rows)),
                     "exit_counts": dict(collections.Counter(str(r["exit_code"]) for r in rows)),
                     "outer_timeouts": sum(r["outer_timeout"] for r in rows),
                     "missing_wall_observations": len(rows) - len(walls),
                     "launch_errors": sum(r.get("launch_error") is not None for r in rows),
                     "archive_status_counts": dict(collections.Counter(r.get("archive_status", "unknown") for r in rows)),
                     "po_sample_runs_missing": missing_po_samples,
                     "report_error_counts": dict(collections.Counter(error for r in rows for error in r.get("report", {}).get("errors", []))),
                     "observed_wall_seconds": quantiles(walls) if phase == "repeated" else {"n": len(walls), "value": walls[0] if walls else None},
                     "conditional_valid_report_wall_seconds": quantiles([r["wall_seconds"] for r in valid]) if phase == "repeated" else None,
                     "exceeds_10s": sum(x > 10 for x in walls), "exceeds_15s": sum(x > 15 for x in walls),
                     "po_status_counts": dict(counts),
                     "per_po_elapsed_ms_by_status": {status: quantiles(values) for status, values in samples.items()} if phase == "repeated" else None}
            result["groups"].append(group)
    write(BASE / "summary.json", result)


def self_check():
    assert not (BASE / "calibration.json").exists(), "Preserve calibration; use a separate copy to repeat"
    root = Path(tempfile.mkdtemp(prefix="intentower-c02-calibration-"))
    assert quantiles(list(range(1, 21))) == {"n": 20, "p50": 10, "p95": 19, "min": 1, "max": 20}
    assert quantiles([])["p95"] is None and quantiles([7])["p95"] == 7
    protocol = read(BASE / "protocol.json")
    slots = schedule(protocol)
    assert len(slots) == 105 and len({s["slot"] for s in slots}) == 105
    for case in protocol["cases"]:
        assert sum(s["case"] == case["id"] and s["phase"] == "repeated" for s in slots) == 20
        info = {"valid": True, "build_ok": True, "gate": case["gate"], "counts": case["counts"]}
        cmd = {"outer_timeout": False, "launch_error": None, "exit_code": case["exit_code"]}
        assert expected_match(case, info, cmd, True)
        assert not expected_match(case, info, dict(cmd, outer_timeout=True), True)
        assert not expected_match(case, dict(info, valid=False), cmd, True)
        assert not expected_match(case, info, cmd, False)
    fast, slow = root / "fast", root / "timeout"
    fast.mkdir(); slow.mkdir()
    success = run_command([sys.executable, "-c", "print('calibration only')"], fast, 5, 1)
    timeout = run_command([sys.executable, "-c", "import time; time.sleep(10)"], slow, .05, 1)
    assert success["exit_code"] == 0 and not success["outer_timeout"]
    assert timeout["outer_timeout"] and timeout["right_censored"] and timeout["exit_code"] != 0
    write(BASE / "calibration.json", {"task_id": "C-02", "type": "controller calibration only, not model observations",
          "created_at_utc": now(), "root": str(root), "quantiles_and_schedule_and_classification": "passed",
          "controller_sha256": sha(Path(__file__)), "protocol_sha256": sha(BASE / "protocol.json"),
          "real_commands": [success, timeout]})
    print("Calibration passed: quantile/schedule/classification and real timeout; no model data", flush=True)


if __name__ == "__main__":
    {"prepare": prepare, "self-check": self_check, "run": run, "summarize": summarize}[sys.argv[1]]()
