# TASK-T36 — Gate 抽象 M0（MODEL-007）

- **Parent**: INT-003 I-01…I-08、S-01/S-02/S-03；SPEC-003 §3/§5/§8.1/§8.3；phase plan T36。
- **Objective**: 建立不依赖 Rust Gate 判定实现的抽象计数模型，用 Rossi 生成非零 PO，由现有类型化 PO→SMT 管线逐项检查，并检查前提可满足性。
- **Allowed edits**: models/gate/m0.eventb、models/gate/models.json；crates/intentower-cli/examples/t36_premise_consistency.rs（复用现有类型化管线的任务专用检查器）；models/gate/README.md、本任务、tasks/T36-results.json，以及 evidence/examples/P5-T36-* 证据。可在 /tmp 或 artifacts/P5-T36-* 生成隔离产物；交接可准备 tasks/T36-PIN-baseline.json、tasks/T36-PIN-apply.py、tasks/T36-PIN-proposal.md，实际钉入仍须获批后另行执行。
- **Do not edit**: 已有 INT/SPEC、AGENTS、phase plan、approvals/*、project.json、既有模型、生产验证/SMT/求解代码、测试与依赖。不开 T37、不创建 MODEL-008、不提交、不自动钉基线。
- **Representation**: 按 T36 抽象计数要求表示有限必需集合 R 与已解子集 D 的基数 n/d，说明 D⊆R、唯一 ID/完整清单等外部对应条件。模型内使用非负整数与 0/1 布尔编码，不引入集合/量词 SMT 理论；集合身份和逐条源码检查不因计数证明而获得证明。
- **Required state**: 必需数、已解数、存在反例的粗粒度标志、基线/策略/版本/证据有效、构建成功、清单完整、三值判定。反例的各状态计数留 T37；这里只为表达 SPEC §5 的 FAIL 目标保留存在性标志。
- **Acceptance**: 静态检查无错误；Rossi 真正生成 PO 且 total>0；完整清单与所有状态留证；SPEC §5 全部安全目标在计数/来源假设下明确映射；有效全解正例可达，0 PO/前置或证据失效不能 PASS，有效反例优先；各真实 PO 的完整前提以类型化 AST 检查 SAT，反矛盾控制检查 UNSAT；移除非零保护的隔离变异被真实 PO 检查拒绝；独立技术复核无实质遗留；保护文件不变。
- **Commands**: 本机 rossi validate/export --build、intentower verify --model-id MODEL-007、cargo run --locked --offline --example t36_premise_consistency；外层及单次工具均设期限。精确命令、退出码和版本记入证据。
- **Verification boundary**: 模型 PO、前提一致性查询、变异负例和工具编译分别记录；不宣称 Rust Gate 实现、外部标志计算或自然语言 INT→模型已经形式化证明。SAT 前提查询不记作已解 PO；原模型 PO 状态不改写。
- **Repair limit**: 最多两轮实质修正，保留各轮结果；隔离错误变异是负例，不是修复候选。不增加依赖或扩展 F0。
- **Handoff**: 完成仅本任务，给出实际 PO 统计、假设/追溯、技术复核与下一步；M0 冻结须另展示完整方案并获具体操作批准，不能自动刷新批准基线。
