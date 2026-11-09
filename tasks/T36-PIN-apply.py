#!/usr/bin/env python3
"""Fixed T36 M0 pin proposal; --apply requires explicit human operation approval.

This flag is not approval. --check never writes the actual baseline.
"""
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXPECTED = {
    "approvals/baseline.json": "63ad8bbfdf17cd0f1abef4132fef1ece76c21af9fc36586e4056f4f2079a3214",
    "crates/intentower-cli/examples/t36_premise_consistency.rs": "81698d854955339679974f2961b583c1d9d10cf253bb1c6f466532d0c9bfab7a",
    "docs/INT-001.md": "a578966bdd5172a56d8892b173d0362bdbea5ba8e625783fb1f64e06f758e511",
    "docs/INT-003.md": "36e7d89563b05ae2c3285ec94d50299f4101a6bf9ba27555c7178f29bc5d8848",
    "docs/SPEC-001.md": "df75138af1a98fb81541f5ba05b71b6d645649f232b78a7ef13547acb5a7154e",
    "docs/SPEC-003.md": "e2704ab5fe56b7b2b29b9750d30fdaa7fe74a9d0163f49c9080882244c9fbffa",
    "evidence/examples/P5-T36-MODEL-007-report.json": "4b0c98ddf501559bfb3cd2d74a2684d093a43b0f434ab4aeb21b097daa10bddb",
    "evidence/examples/P5-T36-artifacts-v1.tar.gz": "b3b27f4f4334866cf5a1c83eb390c574bcc03d6c8a6fb7fd50256da72b0dd229",
    "evidence/examples/P5-T36-evidence.json": "957c23187dd8cb22073855e5345ebd614054c9fa8246d9482c439db893c6ca16",
    "evidence/examples/P5-T36-premise-consistency.json": "8dddc9527aa4a076335b0c882502f7efac7356baa633f9cf06cd7480d805a101",
    "evidence/examples/P5-T36-zero-po-mutant-report.json": "ef41e9161c5512c6ccba5450ec097ead2b5b847519a1527224d35ab25e76637c",
    "models/counter/counter.eventb": "a07b0aada41af79d1a0b588c2d37207e0cee47dd46a743bed1cf10b149cf2859",
    "models/counter/counter_machine.eventb": "2ba914a48c03ed5da934d25262a1d09ccb1a7f23f30344eaf22ce17669245488",
    "models/counter/m0.eventb": "48560e02cadd9f454e3a4f0bb0c88bed195a93fb340ad6258b0f43f6132c618f",
    "models/counter/m1.eventb": "c244d65ce846201b29ad747c10f91eae393cbbf308f9a683061b9a2659e8e301",
    "models/counter/models.json": "4073b0df6e95a07a648fba2915684d141d2ae15623aa8b45790f805be4028e32",
    "models/gate/README.md": "3cc05ee618946655fe72c16c011aa2555904c58dc66c1c9a29a61590119b7ea2",
    "models/gate/m0.eventb": "206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d",
    "models/gate/models.json": "b66d15ed7fc9cccd3485550a2773f44ae4dde3845b903835d71e3f3548182c34",
    "models/thermostat/models.json": "e957103e30bd7c31a5d6e4300e672a925c5530f9fc9d4b84e04128264d6f5113",
    "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea",
    "project.json": "8bf5814c6380d4c921c2c5c1c8cd30e82ce9e9aa78ff2c5780c1dcb9710cdff1",
    "tasks/TASK-T36.md": "f55ecba6e1eb5411d6826199a9cb2bbb8591b36485ec358cc7e2204186bbd6fa",
    "tasks/T36-PIN-baseline.json": "f042b4622a989e2cc3ce5fd1e7ae8e51fa5ad2f3507a2e38f9b443c06b218b98"
}
TARGET = "approvals/baseline.json"
CANDIDATE = "tasks/T36-PIN-baseline.json"


def main():
    if sys.argv[1:] not in (["--check"], ["--apply"]):
        raise SystemExit("Usage: python3 tasks/T36-PIN-apply.py --check|--apply")
    data = {}
    for relative, expected in EXPECTED.items():
        try:
            content = (ROOT / relative).read_bytes()
        except OSError as error:
            raise SystemExit(f"REFUSED before write: {relative}: {error}")
        actual = hashlib.sha256(content).hexdigest()
        if actual != expected:
            raise SystemExit(f"REFUSED before write: {relative}: expected {expected}, got {actual}")
        data[relative] = content
    if sys.argv[1] == "--check":
        print("PIN PROPOSAL INPUTS OK; no write; explicit operation approval still required")
        return
    # Agent must obtain explicit human approval of this exact displayed proposal.
    try:
        (ROOT / TARGET).write_bytes(data[CANDIDATE])
    except OSError as error:
        raise SystemExit(f"WRITE FAILED: {error}; stop and inspect state")
    print(f"WROTE {TARGET}: {hashlib.sha256(data[CANDIDATE]).hexdigest()}")


if __name__ == "__main__":
    main()
