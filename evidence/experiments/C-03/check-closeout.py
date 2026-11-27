#!/usr/bin/env python3
"""Check actual archived C-03 sources and one explicitly named event snapshot."""
import hashlib
import json
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent
ROOT = BASE.parents[2]
ledger_path = BASE / sys.argv[1]
ledger = json.loads(ledger_path.read_text())
raw_lines = (BASE / "events.jsonl").read_bytes().splitlines(True)
events = [json.loads(line) for line in raw_lines]
index = next(i for i, e in enumerate(events) if e["id"] == ledger["as_of_event"])
prefix = events[:index + 1]
assert hashlib.sha256(b"".join(raw_lines[:index + 1])).hexdigest() == ledger["event_prefix_sha256"]
assert len({e["id"] for e in prefix}) == len(prefix)
assert len({e["boot_id"] for e in prefix}) == 1, "Cannot reconcile across boot IDs"
assert all(a["monotonic_ns"] <= b["monotonic_ns"] for a, b in zip(prefix, prefix[1:]))
span = (prefix[-1]["monotonic_ns"] - prefix[0]["monotonic_ns"]) / 1e9
observed = sum(x["wall_seconds"] for x in ledger["intervals"])
observed += sum(x["seconds"] for x in ledger["interphase_gaps"])
if ledger["open_phase"]:
    observed += ledger["open_phase"]["observed_to_asof_seconds"]
assert abs(span - observed) < 0.000001
transfers = [(e["correlation_id"], e["direction"]) for e in prefix if e["kind"] == "handoff"]
assert len(transfers) == len(set(transfers)) == ledger["known_handoff_count"]
for group in ledger["groups"]:
    rows = [x for x in ledger["intervals"] if (x["cost_window"], x["phase"]) == (group["cost_window"], group["phase"])]
    assert abs(sum(x["wall_seconds"] for x in rows) - group["known_wall_seconds"]) < 0.000001

checked = 0
for manifest in [json.loads((BASE / "closure-input-sha256.json").read_text()),
                 json.loads((BASE / "freeze.json").read_text())["sha256"]]:
    for name, digest in manifest.items():
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name
        checked += 1
assert (ROOT / "README.md").read_bytes() == (BASE / "candidates/01/README.md").read_bytes()
load = json.loads((BASE / "text-load.json").read_text())
for category, total in [("required_sources", "required_text_chars"), ("optional_sources", "optional_text_chars")]:
    for row in load[category]:
        raw = (ROOT / row["path"]).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == row["sha256"]
        assert sum(not c.isspace() for c in raw.decode("utf-8")) == row["chars"]
    assert sum(row["chars"] for row in load[category]) == load[total]
assert load["whole_task_required_text_chars"] is None
assert load["human_active_minutes"] is None
assert all(v is None for v in json.loads((BASE / "human-response.json").read_text())["active_minutes"].values())
result = {"status": "passed", "ledger": ledger_path.name, "as_of_event": ledger["as_of_event"],
          "manifest_hash_checks": checked, "known_directed_handoffs": len(transfers),
          "required_text_chars": load["required_text_chars"], "optional_text_chars": load["optional_text_chars"],
          "checks": ["event-prefix hash", "same-boot ordered timestamps", "span/interval/gap reconciliation",
                     "unique directed handoffs", "phase group sums", "frozen inputs and closure parents unchanged",
                     "README candidate unchanged", "text source hashes/counts", "human minutes remain null"]}
output = BASE / f'checks-{ledger["as_of_event"]}.json'
assert not output.exists(), "Preserve earlier checks"
output.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(result))
