#!/usr/bin/env python3
"""Summarize actual event boundaries; never impute effort or missing durations."""
import collections
import hashlib
import json
from pathlib import Path

BASE = Path(__file__).resolve().parent
raw = (BASE / "events.jsonl").read_bytes()
events = [json.loads(line) for line in raw.splitlines()]
assert len({e["id"] for e in events}) == len(events)
for a, b in zip(events, events[1:]):
    if a["boot_id"] == b["boot_id"]:
        assert b["monotonic_ns"] >= a["monotonic_ns"]
opened, previous_end = None, None
intervals, gaps, handoffs = [], [], []
seen_transfers = set()
cutoff = None


def seconds(a, b):
    if a["boot_id"] != b["boot_id"]:
        return None
    return (b["monotonic_ns"] - a["monotonic_ns"]) / 1e9


for event in events:
    if event["kind"] == "phase_start":
        assert opened is None, "Overlapping phase starts"
        if previous_end:
            gaps.append({"from": previous_end["id"], "to": event["id"],
                         "seconds": seconds(previous_end, event)})
        opened = event
    elif event["kind"] in ["phase_end", "closure_cutoff"]:
        assert opened and opened["phase"] == event["phase"], "Unmatched phase end"
        intervals.append({"phase": opened["phase"],
                          "cost_window": opened.get("cost_window", "setup"),
                          "start_event": opened["id"], "end_event": event["id"],
                          "wall_seconds": seconds(opened, event),
                          "meaning": "tool-marker interval, not precise activity/active-effort allocation"})
        opened, previous_end = None, event
        if event["kind"] == "closure_cutoff":
            assert cutoff is None
            cutoff = event["id"]
    elif event["kind"] == "handoff":
        key = (event["correlation_id"], event["direction"])
        assert key not in seen_transfers, "Duplicate directed handoff"
        seen_transfers.add(key)
        handoffs.append({k: event.get(k) for k in ["id", "correlation_id", "direction", "phase", "cost_window", "detail"]})

groups = []
for window, phase in sorted({(x["cost_window"], x["phase"]) for x in intervals}):
    rows = [x for x in intervals if (x["cost_window"], x["phase"]) == (window, phase)]
    groups.append({"cost_window": window, "phase": phase, "closed_intervals": len(rows),
                   "known_wall_seconds": sum(x["wall_seconds"] for x in rows if x["wall_seconds"] is not None),
                   "unknown_intervals": sum(x["wall_seconds"] is None for x in rows)})
result = {"task_id": "C-03", "as_of_event": events[-1]["id"],
          "event_prefix_sha256": hashlib.sha256(raw).hexdigest(),
          "intervals": intervals, "groups": groups, "interphase_gaps": gaps,
          "open_phase": None if opened is None else {"phase": opened["phase"], "start_event": opened["id"],
             "observed_to_asof_seconds": seconds(opened, events[-1]), "full_duration": None},
          "handoffs": handoffs, "known_handoff_count": len(handoffs),
          "handoffs_by_window": dict(collections.Counter(x["cost_window"] or "before_tracking" for x in handoffs)),
          "closure_cutoff": cutoff, "pre_tracking_duration": None, "whole_task_effort": None,
          "limits": ["Window boundaries are tool-execution markers; payload composition may lie in prior interval",
                     "Implementation marker interval only covers applying prepared text, not full drafting",
                     "Wall time is not agent active effort; nested reviewer/tool durations must not be added again",
                     "Pre-tracking and final mechanical tail operations unobserved; open phases incomplete",
                     "Human actual active minutes are separate, never inferred from these clocks"]}
target = BASE / f'ledger-asof-{events[-1]["id"]}.json'
assert not target.exists(), "Keep previous ledger snapshots"
target.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"ledger": str(target), "as_of": result["as_of_event"],
                  "handoffs": len(handoffs), "open_phase": result["open_phase"]}, ensure_ascii=False))
