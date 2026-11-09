# T36 — MODEL-007 M0 冻结操作待批准方案

**状态：准备具体操作；只有模型技术验收与独立复核通过后，才提交人类批准执行。**

## 操作范围

仅将 `approvals/baseline.json` 替换为固定候选：新增 `models/gate/m0.eventb` 的 SHA256，以及 `model_ids["MODEL-007"] = ["models/gate/m0.eventb"]`。保留全部 7 个既有钉值、3 个既有模型映射、原 approved_by/approved_at/note；预期变为 8 hashes / 4 model IDs。

不修改 project.json，不钉整个 models/gate/models.json，不登记或创建 MODEL-008/M1。模型已在任务内登记 MODEL-007，钉入操作只是冻结该版本，不赋予代码证明或新的语义批准。人类不需要通读或重新批准模型/SPEC 内容。

技术证据汇总在 evidence/examples/P5-T36-evidence.json：96/96 模型 PO 已解，96 组完整前提和 12 个带初态/参数见证为 SAT，矛盾控制 UNSAT；删除非零守卫的隔离变异被 2 条 PO 拒绝。集合/计数桥及外部标志的假设仍保留，独立技术结论记录在 tasks/T36-results.json。

## 完整执行命令（明确获批后才运行）

```sh
set -e
cd /home/mye/src/llm/intentower
python3 tasks/T36-PIN-apply.py --apply
timeout 10s ./target/debug/intentower baseline
git diff --check
```

脚本在写入前核对既有基线、模型、登记映射、审查输入与证据及候选的固定哈希，变化即拒绝并重新展示获批；不动态重算钉值适应变化。`--apply` 本身不是批准。写入错误立即停止并检查文件状态；哈希为流程纪律，不承诺抵御恶意并发。

## 精确哈希与映射

- 新增 `models/gate/m0.eventb`：`206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d`。
- 新增 `MODEL-007` 映射：`["models/gate/m0.eventb"]`。
- 当前基线整文件：`63ad8bbfdf17cd0f1abef4132fef1ece76c21af9fc36586e4056f4f2079a3214`。
- 候选基线整文件：`f042b4622a989e2cc3ce5fd1e7ae8e51fa5ad2f3507a2e38f9b443c06b218b98`。
- 候选 `tasks/T36-PIN-baseline.json`：`f042b4622a989e2cc3ce5fd1e7ae8e51fa5ad2f3507a2e38f9b443c06b218b98`。
- 脚本 `tasks/T36-PIN-apply.py`：`6f329a7a8798823aa9d015967a3fdeda55ce21381ea4bf018e8b74ee6d94b45a`。

基线整文件哈希只用于审批绑定，不写入其自身 sha256。

## 完整最小补丁

```diff
--- a/approvals/baseline.json
+++ b/approvals/baseline.json
@@ -9,12 +9,14 @@
        "project.json": "8bf5814c6380d4c921c2c5c1c8cd30e82ce9e9aa78ff2c5780c1dcb9710cdff1",
        "docs/INT-003.md": "36e7d89563b05ae2c3285ec94d50299f4101a6bf9ba27555c7178f29bc5d8848",
        "docs/SPEC-003.md": "e2704ab5fe56b7b2b29b9750d30fdaa7fe74a9d0163f49c9080882244c9fbffa",
-       "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea"
+       "models/thermostat/th0.eventb": "a3afd84f2611522d0fec97ac8408cac2fa70070f9c5c3d4414d1a9881be136ea",
+       "models/gate/m0.eventb": "206ac991e8ec3f7af4681119c561c9b0292a9e97dc9901f20062d995d9af449d"
 	 
      },
      "model_ids": {
        "MODEL-001": ["models/counter/m0.eventb", "models/counter/m1.eventb"],
        "MODEL-004": ["models/counter/counter.eventb", "models/counter/counter_machine.eventb"],
-       "MODEL-005": ["models/thermostat/th0.eventb"]	 
+       "MODEL-005": ["models/thermostat/th0.eventb"],
+       "MODEL-007": ["models/gate/m0.eventb"]	 
      }
 }
```

## 完整脚本正文

```python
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
```
