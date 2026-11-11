# T41 — v0.1 原型说明与 README 收尾

- **Assignment**：用户“启动T41”；按阶段计划 T41，仅完成 README/原型说明与第二阶段候选，不启动后续实现，不创建公开 release/tag，不提交。
- **Parent Intent**：INT-001 §3/§4/§5、G-01…G-03、C-01…C-06；INT-003 I-01…I-08。派生契约为 SPEC-001 与 SPEC-003；本任务只描述现有契约，不改保护工件。
- **Inputs**：README、计划 T41、AGENTS；上述 Intent/Spec 相关条款；Cargo 配置、project.json、baseline；CLI help/source；T39 语义审查、T40 评估、T33 实验摘要及已提交 P1/P2 结果与独立审阅。
- **Allowed edits / outputs**：README.md、本任务、tasks/T41-results.json、evidence/examples/P5-T41-*；运行产物仅独占临时目录或 gitignored artifacts/refine/T41-demo。无生产文件、模型、schema、依赖、INT/SPEC、approval、计划或旧证据改动。
- **Result**：README 成为当前 v0.1.0 源码原型说明，包含真实 CLI/前置工具/可复现正负例/源码检查入口、证据索引、模型与实现边界、研究限制及明确未实施的第二阶段候选。
- **Acceptance**：
  1. 已实现能力、缺口和历史进度能追到实际命令/已提交证据；不声称源码证明、通用闭卷合成、普适审阅成本收益或整个 MVP 成功。
  2. 实测 README build/help/基线、Gate PASS/FAIL/INCOMPLETE、Gate M0/M1、verify/report/feedback/escalate、schema 检查及无 LLM loop 示例；记录真实退出码/PO/版本/哈希。
  3. Linux/Unix、GNU timeout、版本精确匹配、Cargo offline 缓存、Python jsonschema 等前置条件明确；失败报告保留、原始 ID/重复及前提一致性限制准确。
  4. 既有210 Rust/97 Python结果作为历史测试证据引用；文档任务不重复全套源码测试或新写镜像测试。直接执行说明中的快速命令及独立文档/证据检查。
  5. 本地链接、差异、保护工件和baseline检查通过；对能力与研究有效性声明做非作者限定复核，解决实质发现。
- **Proof obligations**：本任务不产模型，not_applicable。示例重跑的模型 PO 单独记录，不当作 README 或 Rust 正确性证明。
- **Approval**：无新增未决意图选择，无基线操作；若核验发现真正的语义选择，只暂停相关描述并按 AGENTS §3 提交裁定。
