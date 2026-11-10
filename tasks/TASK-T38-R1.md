# TASK-T38-R1 — 落实重复 PO 裁定并修复独立审阅发现

- **Parent**: T38；用户本轮明确裁定「退出 2，在独立失败诊断中保留逐次原始清单，保留旧正式报告」；INT-003 / SPEC-003；P5-T38-runtime-review / semantics-review 的三项实质发现。
- **Scope**: 这是原 T38 到达两轮修正上限并完成非作者 Codex 审阅后的有界续作，保留旧轮次/失败/审阅事实。本次结果为：已裁定的重复拒绝接口与三个边界修复通过同一测试集合及重新独立复核。
- **Bounded steps (split before editing the fourth file)**: 两路非作者先审阅原始观测设计，确认 CLI 层无法恢复原管线已改写的状态。R1-A 为原始观测/诊断数据通路（policy.rs、report.rs、main.rs，≤3文件），输入是现有 typed Outcome，验收是重复+源/PO漂移时逐次原始数据无损且正式报告不加字段。R1-B 为边界修复（policy.rs、gate_context.rs、main.rs，≤3文件），验收是全部失败写入保护、实际先读点/末期复读点的FIFO拒绝、原构建诊断保留。main 顺序编辑；两步联合如实涉及4个生产文件，仍属同一T38续作；不是在任一步完成后开始T39。
- **Engine metadata and input boundary**: policy.rs 给 Decision 保存 freshness 改写前的 raw_outcomes，并对源快照、PO采集和末期复读执行普通文件/可读性检查；judge 条件/计数/状态含义与 encoder/solver 不改。重判传播该快照；其它早退保留空列表，不反推状态或重新求解。正式 report / verify 不序列化新字段。
- **Allowed direct docs/tests**: 忠实回填 INT-003（用户已裁定，不代签）、同步派生 SPEC-003 与追溯；现有 T38 测试/夹具/变异驱动、coverage/results；本任务与 tasks/T38-R1-*、evidence/examples/P5-T38-R1-*。准备 T38-R1-PIN 固定提案；所有旧证据/原审阅记录保持。
- **Protected**: 不修改模型、模型映射、实际 approvals/*、project.json、旧证据、生产 judge 的判定条件、PO loader/SMT/solver、依赖、AGENTS 或阶段计划。不提交、不开始 T39，不自动重钉。
- **Contracts**: 独立失败诊断 format_version=1 / artifact_type=gate_inventory_failure / verification_started=true，无 schema_version 或正式 gate 判定；逐次 raw_obligations 与当前 freshness 状态清单分列。重复清单中的原 NOT_DISCHARGED 也不授权正式 FAIL；始终退出2。其它有效清单的反例优先保留，verify 不新增 Gate 前置。
- **Guard boundary**: 捕获起始基线时先确认可读普通文件；解析成功后保留全部已知钉住路径与已钉ID manifest，再进入可失败的策略验证。不能可靠取得保护边界时只报告原错误而不尝试写诊断。保留工作流护栏/非恶意竞态隔离的原支持边界。
- **Verification**: 新回归先复现三条审阅发现；修复后无过滤 Rust/Python 与原三个 Rust mutant 对照。INT/SPEC 的新钉值只在隔离候选基线上演练完整检查，真实基线获具体操作批准前保持原字节。所有命令/退出码与原始证据留存。
- **Review / limits**: 冻结后非作者技术复核，尤其新重复拒绝与旧 M0/M1 证明范围的区别；模型不建模 PO ID 冲突或独立诊断交付，不把旧270条 PO 当作新接口证明。本续作至多两轮实质修正，之后再次交审阅。
- **Handoff**: 提供用户裁定回填、需求/测试映射、独立审阅、真实基线预期两条文档漂移与固定重钉命令/完整脚本/diff/hash。基线操作单独请求批准，无单独 Spec/模型内容批准。
