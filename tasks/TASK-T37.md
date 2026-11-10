# TASK-T37 — Gate M1 状态计数精化（MODEL-008）

- **Parent**: INT-003 I-01…I-08、S-01/S-02/S-03；SPEC-003 §3/§4/§5/§8.1/§8.3；已冻结 MODEL-007 M0；phase plan T37。
- **Objective**: 建立真实 `REFINES m0` 的 M1，用八种状态计数精化总数/已解数/存在反例，保留判定条件、失效优先和有效反例优先；实际生成并检查精化 PO，原结果完整留证。
- **Allowed edits**: models/gate/m1.eventb、models/gate/models.json（仅追加 MODEL-008）、models/gate/MODEL-008.md；models/gate/README.md（仅阶段状态与交叉引用）；crates/intentower-cli/examples/t37_refinement_checks.rs（复用类型化 PO/编码器的任务检查器）；本任务、tasks/T37-results.json、evidence/examples/P5-T37-*；可在 /tmp/artifacts/P5-T37-* 生成隔离产物。交接可准备 tasks/T37-PIN-{baseline.json,apply.py,proposal.md}。
- **Do not edit**: 冻结 m0.eventb、已有 INT/SPEC/AGENTS/阶段计划、实际 approvals/*、project.json、旧证据/T36 检查器、生产验证/SMT/求解代码、测试与依赖。不开 T38、不提交、不自动钉基线。
- **Representation**: 八个非负计数合为总数；已解数等于 SMT_DISCHARGED 计数；反例标志与 NOT_DISCHARGED 是否非零一致。所有 M0 状态都有显式 gluing；抽象事件的聚合参数保留为由计数唯一约束的形式见证，分支守卫由具体计数给出。保持 F0，不引入集合/量词理论。
- **Invalidation boundary**: 计数表示本轮原观察；invalidate 仅失效判定，保留旧观察，与 M0 一致。发布报告全部重标 STALE 的归一化、真实枚举/版本/哈希计算和 Rust 实现仍不由本模型证明。
- **Acceptance**: 严格静态检查通过；真实 MODEL-008 项目包含 M0/M1 且全部 PO 非空完整记录；实际存在精化类 GRD/SIM PO，不把单独 M0 通过当作精化；实际生成类别和未解/不支持项公开；八类守卫及 gluing 对应 SPEC §5；完整前提可满足且指定具体事件见证可达；移除 UNSUPPORTED 零计数保护的隔离错误变异被实际 PO 拒绝；独立模型/工具证据复核无实质遗留；保护输入尤其 M0 字节不变。
- **Verification**: rossi validate、intentower verify 重新 POG + cvc5；单次工具和外层均有期限。任务检查器仅在真实 typed H/types 上构造前提/见证 SAT 查询，与原始 PO discharge 分开。反矛盾控制须 UNSAT。完整源码测试和 T38 实现变异不在本任务。
- **Repair limit**: 最多两轮实质修正；保留各轮证据，错误变异是预期负例。不能修改冻结 M0 或静默扩展 F0 换取通过。
- **Handoff**: 给出 M0/M1/精化类别的实际 PO 统计、集合/计数桥与条件来源边界、独立复核和下一步；模型技术内容不请求人工批准。最终 M1 冻结须展示精确命令/diff/哈希并获明确操作批准，保留 M0 哈希与既有映射，不钉整个 manifest。
