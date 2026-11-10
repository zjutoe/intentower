#!/usr/bin/env python3
"""Fixed T37 M1 pin proposal; --apply requires explicit human operation approval.

This flag is not approval. --check never writes the actual baseline.
"""
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXPECTED = {
    "AGENTS.md": "b49a102f95a2dd60842c6ebe5c7a3dd33bbe71d84b6dd86f509935039ba36ed9",
    "approvals/baseline.json": "f042b4622a989e2cc3ce5fd1e7ae8e51fa5ad2f3507a2e38f9b443c06b218b98",
    "crates/intentower-cli/examples/t37_refinement_checks.rs": "b73085fdf19c0ae94b249224c6898243e04143e1de3035bcd9e9d429b3ad073c",
    "docs/INT-001.md": "a578966bdd5172a56d8892b173d0362bdbea5ba8e625783fb1f64e06f758e511",
    "docs/INT-003.md": "36e7d89563b05ae2c3285ec94d50299f4101a6bf9ba27555c7178f29bc5d8848",
    "docs/SPEC-001.md": "df75138af1a98fb81541f5ba05b71b6d645649f232b78a7ef13547acb5a7154e",
    "docs/SPEC-003.md": "e2704ab5fe56b7b2b29b9750d30fdaa7fe74a9d0163f49c9080882244c9fbffa",
    "evidence/examples/P5-T37-MODEL-008-report.json": "e9b69a6210fade3a4a9758eb60375fb9dfb10fbd0d960b7fd34a7b6d66054804",
    "evidence/examples/P5-T37-artifacts-v1.tar.gz": "416deae95448b2a60732008d3a9db208dab431efc5c4e7628fcc0fcf9d9e7ff1",
    "evidence/examples/P5-T37-evidence.json": "ff94aac8f45f4e64b53c52b0b4038a2e695a77ea2c9cc4137fdd91231e79da50",
    "evidence/examples/P5-T37-refinement-checks.json": "cb13abd0606c111c84d657fd183101062d543dea0e8e32838f6e7df54ce600cf",
    "evidence/examples/P5-T37-unsupported-mutant-report.json": "de2cb6393f549bbaa767451812272ff6bf2faeaa340bc3029ef637c5c8022a95",
    "models/counter/counter.eventb": "a07b0aada41af79d1a0b588c2d37207e0cee47dd46a743bed1cf10b149cf2859",
    "models/counter/counter_machine.eventb": "2ba914a48c03ed5da934d25262a1d09ccb1a7f23f30344eaf22ce17669245488",
    "models/counter/m0.eventb": "48560e02cadd9f454e3a4f0bb0c88bed195a93fb340ad6258b0f43f6132c618f",
    "models/counter/m1.eventb": "c244d65ce846201b29ad747c10f91eae393cbbf308f9a683061b9a2659e8e301",
    "models/counter/models.json": "4073b0df6e95a07a648fba2915684d141d2ae15623aa8b45790f805be4028e32",
    "models/gate/MODEL-008.md": "22a9352e5cf91cfd705c3df680bffdd75e2c3a6d7cba336740587b20e98b0b75",
    "models/gate/README.md": "d089b80f80d699916891792034dd9ce79f9738eba7fa682c8ce869dea67a1bef",
    "models/gate/m0.eventb": "206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d",
    "models/gate/m1.eventb": "1386183165704426ceabdb6115eab98a28da044887ef5163ab5f8924dbd288f8",
    "models/gate/models.json": "60c773a7d999d3526f1a349d5dd5cab21feb36379b3a1dccf21261196f7fdef3",
    "models/thermostat/models.json": "e957103e30bd7c31a5d6e4300e672a925c5530f9fc9d4b84e04128264d6f5113",
    "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea",
    "project.json": "8bf5814c6380d4c921c2c5c1c8cd30e82ce9e9aa78ff2c5780c1dcb9710cdff1",
    "tasks/T37-PIN-baseline.json": "abbacd73bc76982c20278dec93f048c5ecf0a21b78bbdb7e970481e34d47e1b3",
    "tasks/TASK-T37.md": "8f6533845d281aa79e17daf28ce11ba43a467e4e6797e4311f205887b0cceaa0"
}
TARGET = "approvals/baseline.json"
CANDIDATE = "tasks/T37-PIN-baseline.json"


def main():
    if sys.argv[1:] not in (["--check"], ["--apply"]):
        raise SystemExit("Usage: python3 tasks/T37-PIN-apply.py --check|--apply")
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
