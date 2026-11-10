# TASK-T39 — Gate Semantic Review

- **Parent Intent**: INT-003 I-01…I-08、S-01…S-05、Q-01…Q-07；parent Spec: SPEC-003，特别是 §5、§6、§8.2、§10。任务来源为阶段计划 P5/T39；用户指派「启动T39」。
- **Frozen subject**: 已提交 T38 的 HEAD `81cd6fd`。开工工作区干净，实际基线检查通过（9 hashes / 5 model IDs）。
- **Result**: `evidence/examples/P5-T39-gate-review.md` 保存按 ADR-0003 命名的正式审查正文；计划指定的 `evidence/examples/gate-review.md` 保存结论与正文入口。只向非作者审阅者展示 INT、SPEC、M0/M1、不变量、PO 结果、源码测试摘要及风险，核对映射与支持边界。审阅不是重新证明，也不通过展示旧 PASS 授权当前模型。
- **Allowed edits**: 本任务、`tasks/T39-results.json`、`evidence/examples/gate-review.md`、本轮 `evidence/examples/P5-T39-*`。零生产文件；不修改 INT/SPEC、模型、baseline、策略、现有测试或旧证据，不提交、不开始 T40。
- **Inputs**: INT-003、SPEC-003；`models/gate/{m0,m1}.eventb`；T36/T37 正例、负例、前提一致性及独立复核证据；T38 coverage/results/独立复核/实际 PIN 执行记录。额外控制输入仅为 AGENTS、T39 计划行、证据命名 ADR、实际基线/策略/模型映射及其中已明确引用的证据文件。
- **Review boundary**: 非作者评审不读取 Rust/Python 实现或测试源码；源码行为依据明确标注的测试摘要与既有独立技术审阅。不能将该限制隐藏成源码穷尽审计。记录实际 agent 身份、隔离上下文及文件哈希；工具未暴露服务模型 ID 时明确写未知，不猜版本或能力等级。
- **Checks**: 核实冻结输入与模型来源；独立检查报告全量 PO/状态/类型、前提查询与负例；逐项列出 I/S、关键 SPEC、M0/M1、PO 与测试摘要映射；明确八状态、前置/失效优先、重复清单的 R8 特例及计数抽象不覆盖的内容；保留真实发现和历史快照限制。
- **Acceptance**: 两类证据分开，不能把模型 PO 当作 Rust 证明；非作者独立审查有具体来源与实际检查；全部 Intent 要点有映射或显式缺口；证明/测试/审查各自范围可追溯；报告及结果链接和哈希有效；原保护输入与旧证据不变。实质发现先处理或如实列为未解决，不能自行放宽意图。
- **Proof obligations**: 本任务不产出或重跑模型 PO；复核历史 96/96（M0）与最终 270/270（含 M0 的 M1 项目），不能相加成 366 条独立义务。
- **Stop**: 交付 T39 后停止，T40 仍需另行指派。
