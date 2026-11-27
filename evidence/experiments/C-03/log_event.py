#!/usr/bin/env python3
"""Append actual C-03 events. This is a task-local record, not a scheduler."""
import datetime
import json
from pathlib import Path
import sys
import time

BASE = Path(__file__).resolve().parent


def append(event):
    path = BASE / "events.jsonl"
    previous = [json.loads(line) for line in path.read_text().splitlines()]
    assert event["id"] not in {row["id"] for row in previous}, "Event id already recorded"
    event.update(recorded_at_utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
                 monotonic_ns=time.monotonic_ns(),
                 boot_id=Path("/proc/sys/kernel/random/boot_id").read_text().strip())
    with path.open("a") as stream:
        stream.write(json.dumps(event, ensure_ascii=False) + "\n")
    print(json.dumps({"recorded": event["id"], "kind": event["kind"], "phase": event.get("phase")}, ensure_ascii=False))


if __name__ == "__main__":
    append(json.loads(sys.argv[1]))
