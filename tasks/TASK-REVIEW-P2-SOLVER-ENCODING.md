# REVIEW-P2-SOLVER-ENCODING — 非 UTF-8 工具流明确失败

- 用户授权 P2 序列第二项；Parent INT-001 C-02/C-06、INT-003 I-03/I-06、SPEC-001 工具错误/退出2契约。
- Allowed edits：生产仅 solver/cvc5.rs；直接 tests/test_solver_tempfiles.py、本任务/results、前缀审阅记录。
- 非 UTF-8 stdout/stderr 不 panic，不接受其中看似 unsat 的文本；返回 TOOL_ERROR/exit2，记录原始字节（hex）及可读诊断、实际状态。已修长标签/临时文件独占与清理不变。
- 验收：两种流分别注入非 UTF-8，包含实际 solver 成功或非零退出；报告合法、状态 TOOL_ERROR、不产生 PASS、保留字节与诊断。原 solver 测试通过，独立复核。
- 不更改 Intent/Spec、版本、schema、baseline；源码证明不适用。完成后继续已授权下一 P2，不提交。
