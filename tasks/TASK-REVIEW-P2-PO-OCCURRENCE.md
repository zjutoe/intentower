# REVIEW-P2-PO-OCCURRENCE — 不复用同名 PO 的首条公式

- 授权：用户提交 P1 后处理 P2；本项是七项中的第一项，结束后继续已授权后续项，新改动不提交。
- Parent：INT-003 I-01/I-05、Q-07/R8；SPEC-003 B-03/B-17；INT-001 C-02/C-06。
- API 事实：锁定 Rossi 0.2.3 仅公开按名 typed load，同文件同名只能取得首条；entry goal/local 私有。非作者设计复核确认保守拒绝可由现有 Intent 派生。
- Allowed production edits：po.rs、gate/inventory.rs、gate/policy.rs；直接 inventory/T38 测试、本任务/results、带任务前缀的审阅证据。
- 行为：在任何 typed load 前拒绝同文件同名；通过 Rossi 的 metadata API 保留每次出现的身份/类型/文件及顺序。typed 项目加载失败时，逐条明确 TOOL_ERROR/未求解，不伪造 formula，不复用首条，不运行 solver；不把已枚举的非零记录写成零 PO。typed 数量与原字节计数仍分开。
- 同文件重复保持 Gate exit2、独立诊断、旧正式报告；跨文件各自唯一名称仍可真实求解，fullID 冲突由已修 P1 拒绝。现有 mixed/freshness 测试改为跨文件 fullID 冲突，保留原所有状态及漂移断言。
- 验收：相异 goal 的同名记录和夹在其中的唯一记录均保留，solver 零调用；typed loader 明确拒绝；独立 metadata 包括其他文件；原正常 typed 测试与 inventory/T38 通过；非作者冻结复核。
- 不变：依赖/版本、Intent/Spec、模型、基线、schema、原证据；无源码形式证明。每项最多两轮失败修复。
