# REVIEW-P1-PO-IDENTITY — 按正式 PO 身份拒绝重复

- 授权：用户“依次修复3个P1问题”的第二项；第一项已独立复核通过。完成本项后继续已授权第三项，不提交。
- Parent：INT-003 I-02、S-01、Q-07/R8；SPEC-003 G-B、B-03/B-17 及独立重复清单诊断。
- 问题：查重使用 `(BPO文件名, 局部ID)`，正式报告使用 `full_id()`；不同文件名可能产生相同正式 ID，使重复清单 PASS。
- Allowed edits：生产仅 `crates/intentower-cli/src/gate/inventory.rs`；直接测试 `crates/intentower-cli/tests/t38_gate_boundaries.rs`；本任务、results.json 和带任务前缀的审阅证据。保留第一项改动。
- 行为：以实际 `Po::full_id()` 为唯一性键，重复时保留所有 occurrence、标记 DUPLICATE_PO；沿用 Gate 的 R8 独立诊断、exit2、保留旧正式报告，不重命名或去重。
- 验收：真实 Rossi 导出后注入相同内容 `m.bpo.bpo`，即使全部已解也退出2；无/有旧报告均正确；反例也不改变重复拒绝；不同组件的相同局部 ID 仍允许正常 PASS/FAIL。先观察旧查重失败，再验证修复；inventory 与 T38 回归、非作者限定复核通过。
- 不修改：PO loader/公式解析、schema、Intent/Spec、模型、基线、依赖及历史证据；审查 P2 的同名 occurrence 公式绑定另案保留。仅修复身份查重，不声明新的源码证明。
- 模型证明：不适用；临时模型是源码回归。最多两轮失败修复。
