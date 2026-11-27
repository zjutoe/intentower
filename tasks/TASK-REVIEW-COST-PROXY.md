# REVIEW-COST-PROXY — 人类审查成本改用必读文本长度

- 用户裁定（2026-11-27，本轮原话）：“我建议后续不必记录人类阅读和反馈的时间，改用需要人类阅读的文本长度作为人类审查成本的代理变量”。
- Parent：INT-001 G-01、§3/§4；计划 RQ-01/RQ-05、§4.3。parent: infrastructure-only（研究测量规则迁移）；SPEC-001 的工具契约不受影响。
- 单一结果：将该裁定回填 INT 和现行计划，确定可复核的文本长度口径，撤回 C-03 尚未完成的人工计时要求；旧观察及冻结协议保留原样。
- Allowed edits：docs/INT-001.md、Intentower_Phase1_Research_Development_Plan.md、AGENTS.md 的计量指引；docs/review-cost-metric.md；本任务和 tasks/REVIEW-COST-PROXY-results.json；tasks/C-03-results.json、evidence/experiments/C-03/status.md 及新增迁移说明；evidence/experiments/REVIEW-COST-PROXY/**。
- 不改 README 既有差异、生产代码、模型、SPEC、已完成任务/原始数据、C-03 冻结协议及表单；不提交。baseline.json 仅准备单项重钉方案，展示完整命令和旧/新哈希后另请人类批准，未批准不执行。
- 验收：当前 INT/计划不再要求人工分钟数；代理指标单位、必读范围、选读/重复/变更计数、局限明确；无默认新阈值或分钟换算；历史保留且 C-03 不再等待时间表；非作者独立复核语义和迁移；只读基线检查如实报告预期 INT 漂移、准备可复核重钉方案。
- 不将缺少历史计时改成通过，不以文本较短证明理解正确或总体成本更低；理解正确性判据保持。C-03 最终账本结项留在其独立任务，本任务只迁移现行要求。
- 检查：限定 diff、旧证据哈希、代理口径样例、baseline 只读核验、独立技术复核。无源码/模型测试。交接说明保护操作批准是否待执行。
