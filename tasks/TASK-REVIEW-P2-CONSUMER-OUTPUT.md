# REVIEW-P2-CONSUMER-OUTPUT — 摘要与反馈不得覆盖输入证据

- 用户授权 P2 第四项；Parent INT-001 C-01/C-02/C-06、INT-003 I-05；SPEC-001 报告/反馈证据契约。
- Allowed edits：生产 main.rs，tests/test_output_aliases.py、本任务/results/独立审阅记录。
- report/feedback/escalate 的文件输出复用现有路径保护：拒绝覆盖输入 JSON 或其中声明的输入，包括模型、PO、policy 的同路径/符号链接/硬链接。
- 在创建输出目录/写入之前检查；拒绝 exit2，保留字节。独立路径正常交付，已有历史报告读取与 stale 行为不变；输出 I/O 错误显式返回2。
- 验收：三个消费者逐一测试输入报告、模型、PO、policy 及链接别名；正向输出与既有 aliases/reader 回归；独立复核。
- 无保护文件/Intent/Spec/baseline 改动，不提交，不声明源码形式证明。
