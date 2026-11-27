# 阶段一最终结项

阶段一交付 **Intentower v0.1.0 模型验证原型**。从获批意图、派生规范、Event-B 精化到 PO 和运行证据，已有可重放的实例；Pi 在一个有界实验中使用反馈修复了候选模型。**整体 MVP 成功尚未建立**：原计划要求十项完成标准全部满足，其中 DoD-08 所要求的摘要理解证据仍不充分。[原完成标准](../Intentower_Phase1_Research_Development_Plan.md#7-第一阶段完成标准definition-of-done) · [十项逐条对照及初次结项](phase1-closeout.md)

## 最终交付

源码与规则核验基点为 `4ba5eb9`。用户批准 INT 并裁定展开时遇到的重要选择。Agent 派生 SPEC，非作者先据获批 INT 记录验收场景，再对照 SPEC 检查遗漏与冲突。[项目规则](../AGENTS.md) · [方法示例](methodology.md)

`verify` 报告所选模型的证明结果，保留 SMT 输入和工具输出。Gate 重新核对基线、模型身份、工具版本、当前输入及组件清单，再作验收判定。缺少整个组件时，即使其余义务全部解出也返回 `INCOMPLETE/2`；额外组件的证明或反例不能代替所选模型的证据。[场景与回归记录](../tasks/REVIEW-INT-SCENARIOS-results.json)

## 五个研究问题的结论

| 研究问题 | 结项时证据支持的判断 |
|---|---|
| RQ-01 仅审阅意图或摘要能否理解承诺与风险 | 一名有经验的参与者在两次观察中分别完全满足 7/10 和 9/10 个内容项，均未达到预定的 10/10。两次材料和反馈条件不同，不能据差值推断理解力提升。[C-01](../evidence/experiments/C-01/result.md) · [C-01 v2](../evidence/experiments/C-01-v2/result.md) |
| RQ-02 能否在固定高层约束下自动精化 | 三次开卷主实验和一次单列的种子反馈修复支持个案可行性。三次候选验证上限只统计编排器的 Gate 调用。恒温器 INT-002 依裁定保留为历史草案。通用闭卷成功率仍未知。[P4 复核](../approvals/P4-GATE.md) · [C-04 裁定](../tasks/C-04-results.json) |
| RQ-03 验证反馈是否适合频繁迭代 | C-02 的五个固定工作负载共运行 105 次，全部符合预期，含 63 次 PASS、21 次 FAIL、21 次 INCOMPLETE。在当时的主机和 debug 构建上，270 条 PO 的模型后续 20 次完整 Gate 调用 P95 为 4.261 秒。[测量条件与结果](../evidence/experiments/C-02/result.md) |
| RQ-04 能否防止虚假成功 | 已测故障涵盖重复、缺失、额外组件、输入漂移、工具失败和报告来源混淆。数学义务生成仍依赖 Rossi，SMT 结论依赖编码和 cvc5。Rust 实现的保障来自源码测试与审阅。[Gate 语义审查](../evidence/examples/P5-T39-gate-review.md) · [独立场景回归](../tasks/REVIEW-INT-SCENARIOS-results.json) |
| RQ-05 方法的额外负担是否可控 | C-03 按修订后的口径完成，保存的两份必读材料共 1,685 个非空白字符；可选材料另计。一次文档维护的文本量不能推出全流程耗时、认知成本或总体节省。[C-03 结果](../evidence/experiments/C-03/result.md) · [成本指标定义](review-cost-metric.md) |

初次结项列出的 C-01 至 C-04 均已有结果或明确裁定。C-05 是阶段二的范围选择，模型与实现代码的形式对应仍待独立 INT 界定。阶段一结项保留上述研究限制。

## 收尾复验

在 `4ba5eb9` 的干净检出中，225 项 Rust 测试和 102 项 Python 测试全部通过。基线核对通过，覆盖 9 个文件哈希和 5 个模型 ID。另用真实 Rossi 与 cvc5 复跑了三个模型。[命令与交付记录](../tasks/PHASE1-FINAL-results.json)

| 模型 | 义务结果 | Gate / 退出码 |
|---|---|---|
| MODEL-008，Gate M0+M1 | 270 条全部解出，含父模型义务 | PASS / 0 |
| MODEL-002，错误计数器 | 18 条解出，1 条候选反例，1 条不支持 | FAIL / 1 |
| MODEL-001，含不支持表达式 | 19 条解出，1 条不支持 | INCOMPLETE / 2 |

C-02 的 105 次历史调用从归档独立复算；性能数据仍属于原测量版本。C-03 的必读与可选文本长度也从保存的交付材料复算。上述复验没有新增人工观察。
