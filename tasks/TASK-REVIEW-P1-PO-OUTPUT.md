# REVIEW-P1-PO-OUTPUT — 保护本轮 PO 不被报告覆盖

- 授权：用户“依次修复3个P1问题”；本任务为第一项，完成技术复核后按该授权继续第二项，不提交。
- Parent：INT-003 I-01/I-02/I-05/I-06、S-02；SPEC-003 G-I、B-05、R8 独立失败诊断及输出保护；INT-001 C-02/C-03。
- 问题：最后的输出检查只保护验证前已知输入，不包含 `decision.inputs` 中本轮生成的 BPO；晚建软/硬链接可使报告写入破坏自己的证据后仍 PASS。
- Allowed edits：生产文件仅 `crates/intentower-cli/src/main.rs`；直接测试 `crates/intentower-cli/tests/t38_gate_boundaries.rs`；本任务、同名 results.json 和带任务前缀的审阅证据。
- 行为：在写正式报告或独立失败诊断之前，将本轮实际输入路径并入已知保护集合；复用现有路径/inode 检查，碰撞退出2，保留 BPO 和未被外部改动的旧正式报告。verify/gate 均适用。
- 验收：新增真实 Rossi/cvc5 回归覆盖两命令、正式/诊断输出、晚建软/硬链接；原失败先复现再反转；T38 边界与 output-alias 回归通过；正常 PASS/FAIL 不变；非作者限定复核通过。
- 不修改：Intent/Spec、模型、基线、schema、依赖、AGENTS、阶段计划及历史证据；不处理本次审查的 P2 消费者覆盖或产物集合新增问题。不是恶意并发隔离，也不消除检查/写入间竞态。
- 模型证明：不适用（源码修复）；临时模型求解只作为回归证据。每项最多两轮失败修复。
