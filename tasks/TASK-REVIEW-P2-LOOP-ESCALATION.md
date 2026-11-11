# REVIEW-P2-LOOP-ESCALATION — 修复前执行失败分类

- 用户授权 P2 第六项；Parent INT-001 C-02/C-06、INT-003 I-03/I-06；现有 feedback::next_step/ESCALATION 契约。
- Allowed edits：生产 main.rs、scripts/run-refinement.sh；直接 tests/test_refinement_binding.py、tests/test_refinement_timeouts.py，任务/results/审阅证据。
- escalate 增加机器可读的 --next-step-only 单行分类，复用原函数，不解析 Markdown、不复制优先级。
- loop 每轮读取严格校验报告的分类；仅 REPAIR_ROUND 可进入模型修复。TOOLCHAIN_FIRST/EXPERT_OR_SHRINK/CODEX_REVIEW/UNCLASSIFIED_STOP 保留证据、结束并升级；NONE 与失败退出码矛盾时明确拒绝。成功仍需 gate0、候选绑定及 NONE。
- 维持三次验证/两次修复上限、原始 gate.exit、超时终止、最终升级失败拒绝及正常反例修复行为。
- 验收：实际求解工具错误只一轮、零repair；unsupported立即专家升级；UNKNOWN/真实反例仍受cap控制；已有loop/反馈测试，独立复核。
- 不改 Intent/Spec/基线，不提交，不声明源码形式证明。
