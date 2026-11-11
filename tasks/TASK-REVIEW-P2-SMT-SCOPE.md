# REVIEW-P2-SMT-SCOPE — 仅据求解证据声明 SMT 检查

- 用户授权 P2 第五项；Parent INT-001 C-06、INT-003 I-03/I-07，schema 1.0 scope 单向契约 True only if SMT was actually run。
- Allowed edits：生产 gate/policy.rs、report.rs；直接 T38 测试、本任务/results/独立审阅记录。
- Outcome 内部记录 smt_checked；必须编码产生 script 且返回明确 solver 状态（discharged/not_discharged/unknown/timeout/unsupported）。编码失败、metadata-only、TOOL_ERROR 均不作已检查声明；后者可能启动过但缺少可信响应，保守记 false。
- report 从 raw_outcomes 派生，STALE 覆盖不抹去实际运行记录。checked 不等于 proved；不增正式 schema 字段或改变 Gate 判定。
- 验收：全部编码unsupported且零求解为false，mixed/正常unsat/sat为true，solver unsupported/unknown/timeout为true，toolerror/加载失败为false，STALE后的scope保留；针对性测试及独立复核。
- 不改 Intent/Spec/baseline，不提交；源码形式证明不适用。
