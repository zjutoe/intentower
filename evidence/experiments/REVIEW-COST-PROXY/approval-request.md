# REVIEW-COST-PROXY：单项基线重钉操作待批准

本轮用户已裁定：后续用需要人类阅读的文本长度作为成本代理，不再索取人工阅读/反馈时间。已回填 INT-001 G-01 和计划；理解正确性要求保留，历史数据保留，不新增字符上限，不从字符换算分钟。当前 C-03 的计时表请求已撤回。

本次操作只修改 approvals/baseline.json 中 docs/INT-001.md 的一个哈希；其余 8 个哈希、5 个模型映射、原批准身份/日期和历史 note 原样保留。不会提交更改。操作前会核对整个基线文件和 INT-001 的当前哈希，任一变化就停止。

- 受影响路径：docs/INT-001.md 的基线条目。
- 旧 SHA256：`a578966bdd5172a56d8892b173d0362bdbea5ba8e625783fb1f64e06f758e511`
- 新 SHA256：`b8426018181906b81a21426a717e55f2491f9eb3e59bd4cb822cf54dfc7e5674`
- 当前基线文件 SHA256：`2eeb16cab60809997809a69e3e71622017ac86fcb7515a10e8f1e785330a7ced`

完整语义变化已在上面概括；无需通读派生规范。下方是待执行的全部命令和脚本正文，工作目录为 `/home/mye/src/llm/intentower`：

```sh
python3 - <<'PYBASELINE'
import hashlib
from pathlib import Path
baseline = Path("approvals/baseline.json")
raw = baseline.read_bytes()
assert hashlib.sha256(raw).hexdigest() == "2eeb16cab60809997809a69e3e71622017ac86fcb7515a10e8f1e785330a7ced", "Baseline changed; stop"
assert hashlib.sha256(Path("docs/INT-001.md").read_bytes()).hexdigest() == "b8426018181906b81a21426a717e55f2491f9eb3e59bd4cb822cf54dfc7e5674", "Intent changed; stop"
old = b"a578966bdd5172a56d8892b173d0362bdbea5ba8e625783fb1f64e06f758e511"
new = b"b8426018181906b81a21426a717e55f2491f9eb3e59bd4cb822cf54dfc7e5674"
assert raw.count(old) == 1, "Expected one pin"
baseline.write_bytes(raw.replace(old, new))
PYBASELINE
./target/debug/intentower baseline
```

批准后只执行以上命令。任何内容/范围变化须重新展示并获批。

此处需要单独操作批准的依据是 AGENTS.md §3：“Only after receiving that approval may the agent execute the displayed commands.” 用户对指标的裁定授权修改内容，尚未批准这次具体重钉。
