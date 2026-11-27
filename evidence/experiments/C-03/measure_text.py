#!/usr/bin/env python3
"""Retrospective source-text counts for the archived C-03 delivery only."""
import argparse
import hashlib
import json
from pathlib import Path

BASE = Path(__file__).resolve().parent
ROOT = BASE.parents[2]


def measure(path):
    raw = path.read_bytes()
    text = raw.decode("utf-8")
    return {"path": str(path.relative_to(ROOT)),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "chars": sum(not c.isspace() for c in text)}


required = [measure(BASE / p) for p in ["review-packet.md", "human-response.json"]]
optional = [measure((BASE / p).resolve()) for p in [
    "candidates/01/README.diff", "candidates/01/README.md", "review/candidate01.json",
    "../../../docs/phase1-closeout.md", "../C-01/result.md",
    "../C-01-v2/result.md", "../C-02/result.md"]]
result = {
    "task_id": "C-03", "measurement": "retrospective_saved_delivery_sources",
    "rule": "docs/review-cost-metric.md",
    "unit": "non-whitespace Unicode code points in UTF-8 source, including markup/URLs/code",
    "delivery_event": "E027", "required_sources": required,
    "required_text_chars": sum(x["chars"] for x in required),
    "optional_sources": optional,
    "optional_text_chars": sum(x["chars"] for x in optional),
    "new_required_review_packet_at_closure": False,
    "whole_task_required_text_chars": None,
    "human_active_minutes": None,
    "limits": [
        "Old timing/form request withdrawn; counting it does not request rereading or response",
        "Retrospective description, not the original preregistered measurement",
        "Required subtotal covers both complete saved files, including old timing instructions",
        "Optional target texts are separately counted once; no recursive links or actual-read claim",
        "Navigation/chat not fully archived here; no whole-conversation/task total claimed",
        "The separate REVIEW-COST-PROXY approval packet is not part of this README sample",
        "Character length does not establish elapsed time, cognitive difficulty or comprehension"]}
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--out", type=Path, help="save a new observation of current sources to a new file")
args = parser.parse_args()
if args.out:
    result.update(measurement="current_checkout_source_text", delivery_event=None,
                  reference_delivery_event="E027")
    with args.out.open("x", encoding="utf-8") as output:
        json.dump(result, output, ensure_ascii=False, indent=2)
        output.write("\n")
else:
    archived = json.loads((BASE / "text-load.json").read_text(encoding="utf-8"))
    if archived != result:
        recorded = {row["path"]: row for key in ("required_sources", "optional_sources")
                    for row in archived[key]}
        drift = [row["path"] for row in required + optional if recorded.get(row["path"]) != row]
        parser.exit(1, "Archived E027 measurement differs: " + ", ".join(drift or ["measurement metadata"]) + "\n")
print(json.dumps({k: result[k] for k in ["required_text_chars", "optional_text_chars"]}))
