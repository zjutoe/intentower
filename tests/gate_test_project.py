"""Temporary Gate context for existing tool/IO regression fixtures.

This creates test data only, never approvals for the repository. Keep each
fixture's existing pinned model entries; add the real fixed version policy.
"""
import hashlib
import json
from pathlib import Path


POLICY = Path(__file__).resolve().parents[1] / "project.json"


def gate_test_project(root, policy=None):
    root = Path(root)
    policy = Path(policy) if policy is not None else root / "project.json"
    policy.write_bytes(POLICY.read_bytes())
    path = root / "approvals/baseline.json"
    path.parent.mkdir(exist_ok=True)
    baseline = json.loads(path.read_text()) if path.exists() else {"sha256": {}, "model_ids": {}}
    baseline["sha256"][str(policy.relative_to(root))] = hashlib.sha256(policy.read_bytes()).hexdigest()
    path.write_text(json.dumps(baseline))
