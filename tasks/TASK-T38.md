# TASK-T38 — Gate 边界测试与错误实现检出

- **Parent Intent**: 已批准 INT-003 I-01…I-08、S-01…S-05；**Parent Spec**: SPEC-003 §1/§5/§6（B-01…B-18）/§6.3/§8.2；phase plan T38。T36/T37 模型证据只作追溯，不代替源码测试。
- **Result**: 用参数化 Rust 测试覆盖 Gate 的非空/完整义务、八状态、退出码/报告、基线/策略/版本前置与失效优先级；至少一个隔离的故意错误实现被同一测试拒绝。
- **Allowed production edits (3)**: `crates/intentower-cli/src/main.rs`、`src/report.rs`、新增 `src/gate_context.rs`（路径均相对该 crate）。仅接入已有规范要求；`verify` 不新增 Gate 前置条件。
- **Allowed direct tests/docs**: 新增 `crates/intentower-cli/tests/t38_gate_boundaries.rs`、测试夹具/错误注入驱动；适配现有 Rust/Python CLI 测试的当前目录与临时项目基线/策略，保持原断言；本任务、`tasks/T38-{coverage.md,results.json}`、`evidence/examples/P5-T38-*`。中间输出在独占 `/tmp/intentower-t38-*` / `artifacts/P5-T38-*`。
- **Protected**: 不修改 INT/SPEC、模型/模型清单、实际 approvals/* / project.json、旧证据、生产 judge/PO loader/SMT/solver、依赖、AGENTS、阶段计划；不提交、不启动 T39。临时测试项目中的 baseline 是 fixture，不是替项目执行批准或重钉。
- **Implementation gap**: SPEC-003 R4 已裁定的基线/策略/版本前置与复查当前未接入；在上述三文件内补齐，以满足新增测试。最终报告写失败应返回错误/退出2，保留真实错误，不打印成功判定。
- **Binding**: 基线/策略读同份起始字节；manifest 选择和哈希来自同份字节；原样复用 baseline 检查；发布前按起始基准复查已钉项及全部本轮输入。漂移保留完整清单并全部 STALE，优先 INCOMPLETE；不重载新基线恢复有效。
- **Verification**: 先记录新前置测试对旧实现的预期失败，再实现；正例使用真实 Rossi/cvc5。工具/文件错误注入须明确区分，不伪称真实模型反例。运行 Rust/Python 相关及完整现有测试（先检查 fixture/import），有界外部工具；原始输出/退出码留证。冻结 diff 后独立技术复核。
- **Acceptance**: B-01…B-18 与 §6.3 有逐项映射及实际结果；完整 `cargo test --locked --offline` 通过；现有 Python 回归通过；至少一个真实源码变异导致测试失败且原始实现通过；受保护哈希保持；无实质复核遗留。至多两轮实质修正，原始失败证据不覆盖。
- **Limits**: 源码测试不是 Event-B 证明；T37 原模型证明仍带原有工具/集合桥假设。本任务不重跑或扩展模型证明，也不清理历史产物。
