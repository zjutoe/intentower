# REVIEW-P2-REPORT-CONTRACT — 正式报告必须满足冻结格式

- P2 第三项，用户授权连续修复；Parent INT-001 C-02/C-06、INT-003 I-03/I-05/I-06；SPEC-003 机器报告/退出2，冻结 schema 1.0。
- Allowed edits：report.rs、main.rs、scripts/run-refinement.sh，直接测试及本任务/results/审阅证据。
- 正式写入前复用消费者验证器；不能表示的原始 ID 不改名、不放宽 schema。退出2，独立诊断保留 rejected_report 和校验原因，保留旧正式报告。
- 精化循环在接受 PASS 或发送 repair 前验证报告；最终消费者失败也不得成功退出。
- 验收：真实 Unicode 名称模型保留原 ID、原求解结果及旧报告；ASCII 正常通过；注入非法报告的 loop 拒绝；现有报告验证/loop 回归通过，独立复核。
- 无 Intent/Spec/baseline 修改；不声明源码形式证明；新修改不提交。
- 整合检查补充：既有 smt_labels 注入防护回归的非法标签现在 exit2；从独立诊断读取原求解结果，继续逐一断言真实 NOT_DISCHARGED/SMT_DISCHARGED、原ID、完整计数与判定，不以格式拒绝替代 SMT 安全性检查。
