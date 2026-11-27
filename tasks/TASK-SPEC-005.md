# SPEC-005 — 派生并核对 Gate 证据失效后的判定契约

本任务交付 [INT-005](../docs/INT-005.md) I-01、I-02 的派生规范。输入为获批意图、INT-003 Q-07、SPEC-003 §5、SPEC-004 的适用前提、MODEL-008 的失效事件及 Gate 两处生产路径。允许编辑本任务记录、新规范及独立场景审阅记录。

验收要求：覆盖两处检测结果的全部组合、已知变化与无法复查、三种先前判定、原始观测与重复 ID 边界。将后续证明义务连到正常返回的实际字段。非作者先仅据 INT 写下场景，再核对候选规范。已有运行样例与待执行的全域证明分别记录。

## 源码核对与运行样例

按 `a51a028b27689139e17636a36a0b6dd6fb692183` 核对了 Gate 调用处、内外两处 `changed` 分支、`Outcome::mark_stale` 写入的状态、传入 `judge` 的向量及 `finish` 的两个返回点。MODEL-008 的 `invalidate` 只写 `fresh_flag` 和 `decision`。基线命令 `./target/debug/intentower baseline` 退出 0。

```sh
timeout 120 cargo test --locked --offline -p intentower-cli --test t38_gate_boundaries -- --exact \
  review_p2_new_po_artifacts_during_solving_invalidate_the_inventory \
  t38_input_drift_outranks_even_a_real_counterexample \
  t38_r1_raw_duplicate_rows_survive_both_freshness_layers
```

退出 0，3 个测试通过。第一个测试中，本轮新出现的 PO 产物由整理阶段重新枚举发现；另一次运行仅增加无关文本时，原应 PASS 或 FAIL 的判定仍可出现。第二个测试中，最后复查发现 manifest 丢失，即使先前有真实候选反例，最终仍为 INCOMPLETE。第三个测试核对重复 ID 的独立诊断保留原始逐次观测。三者均是已有的运行样例。

## 独立审阅与交接

非作者先从获批 INT 记录 A–G 七个场景，再核对候选规范、两处实际返回路径、Q-07 和模型赋值。七个场景均有条款承接，未发现需人类裁定的新选择。[场景及逐项比对](SPEC-005-independent-review.md)

```yaml
task_id: SPEC-005
status: done
changed_files: [docs/SPEC-005.md, tasks/TASK-SPEC-005.md, tasks/SPEC-005-independent-review.md]
commands_run: ["见上方运行样例及独立审阅记录"]
acceptance: ["passed：条款追溯、四种检测组合、实际返回字段、独立比对及文档链接"]
proof_obligations: {status: not_applicable, total: null}
remaining_risks: ["两处失效传播的全域源码证明及负对照待执行"]
intent_or_spec_changed: true
next_task_suggestion: "验证 SPEC-005 §2–3 从已检测到失效到最终返回值的传播"
```
