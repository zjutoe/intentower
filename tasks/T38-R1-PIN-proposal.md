# T38-R1-PIN — R8 意图裁定与派生规范的固定重钉

**Status: pending_operation_approval**。此文件是待批准的固定提案，实际基线尚未写入。

## 范围

仅更新 approvals/baseline.json 中 docs/INT-003.md 与 docs/SPEC-003.md 两条哈希，以冻结用户已裁定的重复 PO 独立拒绝契约及其技术展开。INT 原文来源见其§7.1；不代填批准身份或日期。
其它7条钉值、全部5个model_ids映射、历史approved_by/approved_at/note保持；仍为 **9 hashes / 5 model IDs**。模型和project.json不变，不钉整个manifest或生产源码。

这不是额外的 SPEC / 模型内容批准。派生内容已技术核验；具体受保护写入仍按 [AGENTS.md §3](../AGENTS.md) 展示后获得明确操作批准。源代码检查、独立复核及候选演练见 [T38-R1-results.json](T38-R1-results.json) 与 [证据索引](../evidence/examples/P5-T38-R1-source-tests.json)。

## 批准后执行的全部命令

```sh
set -e
cd /home/mye/src/llm/intentower
python3 tasks/T38-R1-PIN-apply.py --apply
timeout 10s ./target/debug/intentower baseline
timeout 180s cargo test --locked --offline
git diff --check
```

脚本先核对下列全部固定输入，再一次写入固定候选字节；任何缺失/漂移在写入前拒绝。--apply 参数本身不是批准。执行前若提案、脚本或输入改变，须重新展示并获批准。不包含提交、推送或T39。
真实重钉前的无过滤Rust202项/Python88项及三个错误实现检出均在隔离候选目录完成，真实基线保持原字节。操作后再在真实工作区执行上述baseline及无过滤cargo，避免把候选演练描述成实际已执行。

## 固定哈希

| 路径 | 旧 SHA256 | 新 SHA256 |
|---|---|---|
| approvals/baseline.json | `abbacd73bc76982c20278dec93f048c5ecf0a21b78bbdb7e970481e34d47e1b3` | `2eeb16cab60809997809a69e3e71622017ac86fcb7515a10e8f1e785330a7ced` |
| docs/INT-003.md | `36e7d89563b05ae2c3285ec94d50299f4101a6bf9ba27555c7178f29bc5d8848` | `a84039533ded677161d186412391e7d4521b5049875fef446b7b9106f8be21e3` |
| docs/SPEC-003.md | `e2704ab5fe56b7b2b29b9750d30fdaa7fe74a9d0163f49c9080882244c9fbffa` | `14bb62abd73539abb27177896068261e488c324c71147a71c82a03b56bf9d999` |

执行器 [T38-R1-PIN-apply.py](T38-R1-PIN-apply.py) SHA256：`0a705c06c58c67ac3cb8bfc2350fe7c2ad091ff672daac2747732eab450b1955`。候选 [T38-R1-PIN-baseline.json](T38-R1-PIN-baseline.json)。
完整固定输入清单见下方EXPECTED；该清单用于本次操作防漂移，不是向批准基线增加这些路径。

## 完整基线差异

```diff
--- a/approvals/baseline.json
+++ b/approvals/baseline.json
@@ -7,8 +7,8 @@
        "docs/SPEC-001.md": "df75138af1a98fb81541f5ba05b71b6d645649f232b78a7ef13547acb5a7154e",
        "models/counter/m0.eventb": "48560e02cadd9f454e3a4f0bb0c88bed195a93fb340ad6258b0f43f6132c618f",
        "project.json": "8bf5814c6380d4c921c2c5c1c8cd30e82ce9e9aa78ff2c5780c1dcb9710cdff1",
-       "docs/INT-003.md": "36e7d89563b05ae2c3285ec94d50299f4101a6bf9ba27555c7178f29bc5d8848",
-       "docs/SPEC-003.md": "e2704ab5fe56b7b2b29b9750d30fdaa7fe74a9d0163f49c9080882244c9fbffa",
+       "docs/INT-003.md": "a84039533ded677161d186412391e7d4521b5049875fef446b7b9106f8be21e3",
+       "docs/SPEC-003.md": "14bb62abd73539abb27177896068261e488c324c71147a71c82a03b56bf9d999",
        "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea",
        "models/gate/m0.eventb": "206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d",
        "models/gate/m1.eventb": "1386183165704426ceabdb6115eab98a28da044887ef5163ab5f8924dbd288f8"
```

历史空白和批准元数据原样保留。

## 完整执行器正文

```python
#!/usr/bin/env python3
"""Fixed T38-R1 document repin; --apply requires explicit operation approval.

--check does not write. The --apply flag is not itself human approval.
"""
import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXPECTED = {
    "AGENTS.md": "b49a102f95a2dd60842c6ebe5c7a3dd33bbe71d84b6dd86f509935039ba36ed9",
    "Cargo.lock": "ce2ea65e3bf607cb7e175b7bf6e327217a01794a5d6098abfa7e4bc8c84a899f",
    "Cargo.toml": "2cb34c26d0bc20a862968c785d9be684b91f165f297242247e1391a448d6b795",
    "approvals/baseline.json": "abbacd73bc76982c20278dec93f048c5ecf0a21b78bbdb7e970481e34d47e1b3",
    "crates/intentower-cli/Cargo.toml": "f80fe013fd06657ad137d5e554c741e192b1c48ca26f2d02e605d353f7ed6ecc",
    "crates/intentower-cli/examples/t36_premise_consistency.rs": "81698d854955339679974f2961b583c1d9d10cf253bb1c6f466532d0c9bfab7a",
    "crates/intentower-cli/examples/t37_refinement_checks.rs": "b73085fdf19c0ae94b249224c6898243e04143e1de3035bcd9e9d429b3ad073c",
    "crates/intentower-cli/src/baseline.rs": "0b60c5389834d57c9bc06b8b2713f0030c6309793d5585d42b386cf4f7fe5a92",
    "crates/intentower-cli/src/feedback.rs": "f1192c34214bc3e981aa466a255c53cce6a24cd9c65607b5aad0e595a797bf42",
    "crates/intentower-cli/src/gate.rs": "93d7136a74951d2041843d507d1f81eaf19b8f9e5b51664d29a933e685429fbd",
    "crates/intentower-cli/src/gate/inventory.rs": "b5b4599971c0b2ecb09837fbb9ac105a89992d4681fc580fa9b1c6579cdd81a2",
    "crates/intentower-cli/src/gate/policy.rs": "87ce219e6afd31a1e48200302b3a7cda8c3c03da0061f86521d1af5d521f95fd",
    "crates/intentower-cli/src/gate/provenance.rs": "37aeb97d3356e3e077a20e1c758472a0ed54034a2d6d9bb2ad347d34d8bbf86a",
    "crates/intentower-cli/src/gate_context.rs": "db3106463336f52c6c7b32ed1c0724686b79ee7c610d7a880a437ebed8444c35",
    "crates/intentower-cli/src/lib.rs": "208473b3ed4958ff318ee940e82c9f8aaa2449c9bc0db993843cc5c88923a061",
    "crates/intentower-cli/src/main.rs": "78eb48459b565329db1d74a39f402b7199725fac1ddb891213e1d819f362de57",
    "crates/intentower-cli/src/output_paths.rs": "abf505a20503c0d681be8de1247dca6e15c7522e71ae842b348e541aa66cd110",
    "crates/intentower-cli/src/po.rs": "9875cc642442a6356afd2f140854e9f2851b9833c4cf304039549a5ef994676a",
    "crates/intentower-cli/src/project.rs": "f5c6bf4f715dbf441fbeb1b47ac7dea8243834ca76eb5a02eb447e0930fea71b",
    "crates/intentower-cli/src/report.rs": "f6cb68c4bbf52d74e67ccfa438b751eca89a528f91aed68f03c931c8c566ac47",
    "crates/intentower-cli/src/report/cancellation.rs": "795bf1fd219ffa763e7fb590d8008a61237ee21a61982b9e18f2f8abef959779",
    "crates/intentower-cli/src/report/validation.rs": "40b2b351b75a4a69ef9fb531e15e0985605c46c38d8d7f74cfadc47e74303ee4",
    "crates/intentower-cli/src/smt/arithmetic.rs": "d445626630fc1b82535e35db4b5a68da2d6af058017b23412155f518e6a922d4",
    "crates/intentower-cli/src/smt/atoms.rs": "1f57bfdb09f121d5988a0d0823c308d310556da617e56b289947a7b014d4f541",
    "crates/intentower-cli/src/smt/encode.rs": "1f4eb162f63d2fdede506729cfd93097f005ec5be958bb935dee3d3a4bee27f2",
    "crates/intentower-cli/src/smt/logic.rs": "d8c96a57ce28adc02c81a6f0e3388c192fe92bbd23770051f591ba5c2133ea86",
    "crates/intentower-cli/src/smt/mod.rs": "e470b7e1812600933048909199ed789df069b088b6005b9a1899aaf5aa3ef05e",
    "crates/intentower-cli/src/solver.rs": "a4ad4010998d3dd99421192aa56c019c6711a3003a2c44fb06d41642f9ba3072",
    "crates/intentower-cli/src/solver/cvc5.rs": "af55ace9ba19f081db935e1f0c9a38346ef8d8ae4876680895fc81c24cff9ecf",
    "crates/intentower-cli/src/verify.rs": "7fb49eeaeba85c1c7588a40e98861ccc3bbd6fd42e78cfaeabb67e6c16801174",
    "crates/intentower-cli/tests/baseline.rs": "94627fd317d73d98d778be152999c8d4c8c54a59179d8b87c8b64b0bdbc6cb9a",
    "crates/intentower-cli/tests/boolsort.rs": "14e29c50ab4f3dac3e7017792beca7eb68ccc8d5d6d5033350c4662726725611",
    "crates/intentower-cli/tests/cli.rs": "f581615b26bdc75a3636d98e4bc663348dab71890aa2fe6e113ec8f57f8ecbf5",
    "crates/intentower-cli/tests/cli_gate.rs": "a69b79fd7e385994403859093b9428c214cb05141939dbc46764f54dcd0b46a7",
    "crates/intentower-cli/tests/cli_report.rs": "69d2fb88d5b6ce674f4151865e61ff77c2b366fc4d9d0b5272c91909ac2561aa",
    "crates/intentower-cli/tests/common/mod.rs": "37ec6d632292644e9c1966755729b8812fd71e3906eacaf3636592c0ef4d5c93",
    "crates/intentower-cli/tests/feedback.rs": "9563250fd66966bb3dc2314f449d2270ee0660f17531fcdf334e8e23328a330e",
    "crates/intentower-cli/tests/gate_policy.rs": "a3d908938a1ac8261bb81a7e2e4c6433d566b69c7103e566d8df7bc764dadf3e",
    "crates/intentower-cli/tests/integration_inv.rs": "d2d186a8f8b560e5933c3b6e03d43ac893141ff3af8ab3e1f465360a58b86f19",
    "crates/intentower-cli/tests/integration_refine.rs": "fe9b4eba305b9e360bebf51f1d7e0b07256f85f15e896c7ea5246a5c7bb317ef",
    "crates/intentower-cli/tests/inventory.rs": "582540935258b5840501e3e15444f6c8558e5238b28f8087e49b6317ddf3cb61",
    "crates/intentower-cli/tests/po_spike.rs": "5545abaab794d01f11722206a387a2c63b9bbc0d42ddb4c991e87653d6f577de",
    "crates/intentower-cli/tests/prompts.rs": "8298a3eb77e408b40adda69a1d65c9d7aec9f0dcf4eb8bfb4039960ab38f1b81",
    "crates/intentower-cli/tests/provenance.rs": "59e2319d7eaa3d896259ad0a1ae44226963be08c04048947ba4017fad12b1480",
    "crates/intentower-cli/tests/report_schema.rs": "8f4ef8dc8994a69eb4644af19530bfb6ac81677c4bc4803b59f3b96a0dd75bb2",
    "crates/intentower-cli/tests/report_validation.rs": "124c168d7e44c1a22378c80505cbbb038b4add0dfc2ce233b94a5f0aea662b65",
    "crates/intentower-cli/tests/smt_labels.rs": "9d084e8389dbb135d605e06b990093d62aa0e1247dd199f4c6b664257c9d8cd9",
    "crates/intentower-cli/tests/smt_names.rs": "29fd108870723b8ce4950114ad5ce288874f65c57a300be594d5456c67e9b49b",
    "crates/intentower-cli/tests/solver_diagnostics.rs": "f4b7e42626536de38b3380817f1f2a84b9923ba8af1e2ae28f1244f5fb0c3733",
    "crates/intentower-cli/tests/t38_gate_boundaries.rs": "afa33b0597ef9bee7469111fbe4acaf2e70b4f359a1d6304228a10bb44fa6cbd",
    "crates/intentower-cli/tests/vacuity_warning.rs": "4da593b056ea6106b7f02bfcca2404b652d423120e0c5bd40f64771efa055aab",
    "docs/INT-001.md": "a578966bdd5172a56d8892b173d0362bdbea5ba8e625783fb1f64e06f758e511",
    "docs/INT-003.md": "a84039533ded677161d186412391e7d4521b5049875fef446b7b9106f8be21e3",
    "docs/SPEC-001.md": "df75138af1a98fb81541f5ba05b71b6d645649f232b78a7ef13547acb5a7154e",
    "docs/SPEC-003.md": "14bb62abd73539abb27177896068261e488c324c71147a71c82a03b56bf9d999",
    "evidence/examples/P5-T38-R1-duplicate-diagnostic.json": "3547db8e31a6a887c046a153295423dabda8249aef47f7c279b103f564e4af45",
    "evidence/examples/P5-T38-R1-review-artifacts.tar.gz": "feca046682a30f361a09e733a04e7aac4b575a17b3d218d92862d875a877e7b0",
    "evidence/examples/P5-T38-R1-runtime-review.json": "f428e3ca12a3de6524e0be41cb660cc81e8fe4ee35cf08e3b6c9145c5de000f8",
    "evidence/examples/P5-T38-R1-semantic-review.json": "f1f740aae9c2c7663e0b736ebd20170fbed9b2e498fed461825234bee33d0682",
    "evidence/examples/P5-T38-R1-source-tests.json": "ee7a5d71f5db6f15e74d95267f5f9ca78068d63d48a2e6fa930673318a61b741",
    "evidence/examples/P5-T38-R1-stale-duplicate-diagnostic.json": "81043e7ac6318ff6eafd1031fbc6f91793b0ea4eace6ab0fe7c6887e246b3763",
    "evidence/examples/P5-T38-R1-tests.tar.gz": "0035689d5b758a4bac3d635607b2bc59158cc9768852766d21aae8d32c36b61b",
    "models/counter/counter.eventb": "a07b0aada41af79d1a0b588c2d37207e0cee47dd46a743bed1cf10b149cf2859",
    "models/counter/counter_machine.eventb": "2ba914a48c03ed5da934d25262a1d09ccb1a7f23f30344eaf22ce17669245488",
    "models/counter/m0.eventb": "48560e02cadd9f454e3a4f0bb0c88bed195a93fb340ad6258b0f43f6132c618f",
    "models/counter/m1.eventb": "c244d65ce846201b29ad747c10f91eae393cbbf308f9a683061b9a2659e8e301",
    "models/counter/models.json": "4073b0df6e95a07a648fba2915684d141d2ae15623aa8b45790f805be4028e32",
    "models/gate/m0.eventb": "206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d",
    "models/gate/m1.eventb": "1386183165704426ceabdb6115eab98a28da044887ef5163ab5f8924dbd288f8",
    "models/gate/models.json": "60c773a7d999d3526f1a349d5dd5cab21feb36379b3a1dccf21261196f7fdef3",
    "models/thermostat/models.json": "e957103e30bd7c31a5d6e4300e672a925c5530f9fc9d4b84e04128264d6f5113",
    "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea",
    "project.json": "8bf5814c6380d4c921c2c5c1c8cd30e82ce9e9aa78ff2c5780c1dcb9710cdff1",
    "tasks/T38-R1-PIN-baseline.json": "2eeb16cab60809997809a69e3e71622017ac86fcb7515a10e8f1e785330a7ced",
    "tasks/T38-R1-semantic-diff.md": "4806471134d3213e6c19c8c06aef22be4245c6c0cc9661ba213416e4e780a32b",
    "tasks/TASK-T38-R1.md": "83844f344e0c53fc95f2a59479c24b364a7528cf3d505a9cd763f89ca4d62b29",
    "tests/gate_test_project.py": "375bb1b0d67672c14e87a6525ca78af080432b0b2a45ed51d8efa9d2e99b1a01",
    "tests/t38_check_mutants.py": "916b197fe299b6f44b020219638f0289cbcb25e6fd7fe44a55265fb1259032d4",
    "tests/test_cli_timeouts.py": "7471c20c27e571e8984413463c6c94829f23b0295d8107bb4fb28971a36ac2ea",
    "tests/test_gate_isolation.py": "1d7bcac7878c57ebbabbaabaeee7ee2d0f6f06675bd7a1035df613908e45e3cb",
    "tests/test_missing_tools.py": "f7a939ac5c8af22af3d47af3dbaf5abebd5b3f69f145fd8ac7acdbf4f97e290d",
    "tests/test_nested_timeouts.py": "624879254e7b1b7989290ec9050225aaaf82438b521d89b1096c9f9d2b9a3f2f",
    "tests/test_output_aliases.py": "95045791588cefd4b4660c9f1653d293c385c80719d57515ca0522f0db6c183e",
    "tests/test_refinement_binding.py": "de62f33753002eb8abe5aab7f84b80d66377bfbcfe48a2660da8457fbd677907",
    "tests/test_refinement_dry_run.py": "0582658a7829cdc634bb556ea70d1725b818ad8403be536d0afa663ced229cef",
    "tests/test_refinement_timeouts.py": "bcbd1ec95802c25a5e6d2e377729918cc17fcff4dcd867e573f0e15c3e0a8c0d"
}
TARGET = "approvals/baseline.json"
CANDIDATE = "tasks/T38-R1-PIN-baseline.json"


def main():
    if sys.argv[1:] not in (["--check"], ["--apply"]):
        raise SystemExit("Usage: python3 tasks/T38-R1-PIN-apply.py --check|--apply")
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
        print("PIN INPUTS OK; no write; explicit operation approval still required")
        return
    # Execute only after approval of this exact displayed operation.
    try:
        (ROOT / TARGET).write_bytes(data[CANDIDATE])
    except OSError as error:
        raise SystemExit(f"WRITE FAILED: {error}; stop and inspect state")
    print(f"WROTE {TARGET}: {hashlib.sha256(data[CANDIDATE]).hexdigest()}")


if __name__ == "__main__":
    main()
```
