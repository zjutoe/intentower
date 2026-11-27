# SPEC-006 — 派生并审阅已记录输入的复查契约

落实 [INT-006](../docs/INT-006.md) I-01、I-02，承接 [SPEC-005](../docs/SPEC-005.md) 的两个失效信号入口。允许编辑本任务记录、新规范及独立场景审阅记录。核对输入为两处生产复查、摘要函数、JUDGE-DRIFT 的适用边界及相关回归样例。

验收要求：把三种单项结果、同条记录的比较基准、任意位置的异常、空或全匹配清单、已有失效的保留分别对应到两个阶段。非作者仅从获批 INT 写下验收场景，再与候选规范和实际源码比对。此任务交付规范，全域源码验证另行执行。

## 生产路径与实测

核对了 `policy.rs::changed_inputs` 到本轮 PO 产物复枚举及 `!changed.is_empty()` 的连接，以及 `GateContext::finish` 从起始基线问题、逐条重读到 `changed.is_empty()` 的连接。前者先求出逐项贡献，后者在已有原因列表上累积。两者都把当前读取的字节送入摘要函数，与同行的 `input.sha256` 比较。

```sh
timeout 120 cargo build --locked --offline -p intentower-cli --bin intentower
timeout 120 python3 -B tests/test_gate_isolation.py \
  GateIsolationTests.test_source_edit_preserves_the_verified_hash_and_refuses_pass \
  GateIsolationTests.test_source_deletion_during_solving_is_stale \
  GateIsolationTests.test_policy_edit_during_solving_is_stale
```

构建与测试均退出 0，三个现有真实 CLI 回归通过。修改模型源、删除模型源和修改策略的运行均得到 `INCOMPLETE`；模型源与策略的修改用例还核对了报告所绑定的原摘要。第一个用例在随后独立运行中对新模型得到 `FAIL`。这些是端到端样例，不能单凭最终返回值定位哪一处发现了异常。`./target/debug/intentower baseline` 退出 0。

## 独立审阅与交接

非作者先封存 S01–S13，再逐项比对候选规范，并独立核算这 13 个场景的信号结果。覆盖摘要互换、唯一异常的首中末位置、跨阶段异常后再次匹配，以及空序列在 B 入口的可达性限制。四个生产源文件与所列版本一致，未发现需回到 INT 裁定的选择。[事前场景与逐项结果](SPEC-006-independent-review.md)

```yaml
task_id: SPEC-006
status: done
changed_files: [docs/SPEC-006.md, tasks/TASK-SPEC-006.md, tasks/SPEC-006-independent-review.md]
commands_run: ["见上方命令、实际结果及独立审阅记录"]
acceptance: ["passed：两处复查、信号累积和与 SPEC-005 的连接", "passed：独立场景比对、回归样例及父版本核对"]
proof_obligations: {status: not_applicable, total: null}
remaining_risks: ["两处生产复查逻辑在全输入域内的源码验证待执行"]
intent_or_spec_changed: true
next_task_suggestion: "验证 SPEC-006 §3，从实际读取结果、逐项比较到两处失效信号"
```
