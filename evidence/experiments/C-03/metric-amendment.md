# C-03 后续计量要求迁移（2026-11-27）

依据用户本轮裁定及 [REVIEW-COST-PROXY](../../../tasks/TASK-REVIEW-COST-PROXY.md)：撤回 E027 发出的人工计时/表单请求。无需再填写 human-response.json，也无需补报阅读或反馈分钟数。当前讨论是测量规则裁定，不冒充 README 的人工审阅反馈。

原 TASK-C-03、protocol.json、freeze.json、review-packet.md、空白表单、事件及账本快照保留原样；其计时要求仅描述当时协议，以本说明为后续工作的覆盖规则。M3 原人工时间采集标记 not_run / superseded_by_user_decision，不变成 passed，不把未知时间填 0。旧协议的“真实人工反馈后闭账”条件不再是继续工作的要求，后续采用文本长度和 Agent 技术复核收尾。

后续按 [新口径](../../../docs/review-cost-metric.md)统计实际要求人类阅读的文本，材料交付不以人工回应或批准整份派生文档为必要条件；用户仍可自愿指出问题。不得把新长度指标说成原协议预先设定的测量，不追认完整成本已量化。

此次规则迁移不执行 C-03 最终账本结项。旧 E026 awaiting_human 区间在迁移时结束，仅代表标记间墙钟，包含讨论/调度，不能解释为人类用时；新任务的政策修订/基线操作不计入原 README 维护成本。C-03 后续收尾从新标记开始，间隔如实保留。当前 needs_review 只指 Agent 最终汇总/复核待完成，不再等待人工计时。
