# MODEL-008 — Gate M1 八状态计数精化

- **Baseline**: frozen（已按 T37-PIN 的明确操作授权钉入批准基线；[执行记录](../../evidence/examples/P5-T37-pin-execution.json)）
- **Technical review**: 结论见 `tasks/T37-results.json`，不请求人工模型内容批准。
- **Task / Parent**: T37；INT-003 I-01…I-08、S-01/S-02/S-03；SPEC-003 §3/§4/§5/§8.1；MODEL-007。
- **Source**: `m1.eventb` 的 `REFINES m0`，项目包含原样的 `m0.eventb`。MODEL-007 映射保持，追加 MODEL-008 对应 `["m0.eventb", "m1.eventb"]`。
- **Scope**: 纯布尔逻辑与 QF_LIA 的数据精化。未修改冻结 M0、INT/SPEC、验证器或依赖。

## 1. 具体状态与完整对应关系

M1 用 15 个具体变量替换 M0 的 10 个抽象变量，不把 M0 变量当作新的具体存储。
八个计数均为非负整数，无人为上限；各名称与 SPEC 的状态对应：

| 状态 | M1 计数 |
|---|---|
| SMT_DISCHARGED | `smt_discharged_count` |
| NOT_DISCHARGED | `not_discharged_count` |
| UNKNOWN | `unknown_count` |
| TIMEOUT | `timeout_count` |
| UNSUPPORTED | `unsupported_count` |
| TOOL_ERROR | `tool_error_count` |
| STALE | `stale_count` |
| MISSING | `missing_count` |

记八个计数之和为 T，七个非 SMT_DISCHARGED 计数之和为 U。11 条 gluing 不变量明确连接**全部**抽象状态：

| M0 状态 | M1 对应 |
|---|---|
| `required_count` | T |
| `discharged_count` | `smt_discharged_count` |
| `counterexample=0` | 当且仅当 `not_discharged_count=0` |
| `counterexample=1` | 当且仅当 `not_discharged_count>0` |
| `baseline_ok` | `baseline_flag` |
| `policy_pinned` | `policy_flag` |
| `versions_match` | `versions_flag` |
| `evidence_fresh` | `fresh_flag` |
| `build_ok` | `build_flag` |
| `inventory_complete` | `inventory_flag` |
| `verdict` | `decision` |

六个具体条件仍编码为 0/1，decision 仍为 0 PASS、1 FAIL、2 INCOMPLETE。
计数表示被 Gate 判定对象的义务状态，不是本精化项目自身的 270 条模型 PO。
八个计数之和、已解数与反例存在性的**数值关系**由精化 PO 检查；真实 PO 集合/子集到这些计数的构造仍是 M0 中声明的外部对应关系，没有新增集合/量词理论或机器证明该集合桥。

## 2. 事件、参数及来源假设

INITIALISATION 将全部计数和条件置 0，decision=2，与 M0 初态对应。
三个 `assess_*` 事件显式 REFINES 对应抽象事件，接收八个新计数和六项新条件，并整体替换本轮观察。
抽象的 `next_required / next_discharged / next_counterexample` 参数保留为形式聚合见证：

- next_required 必须等于八个新计数之和。
- next_discharged 必须等于新的 SMT_DISCHARGED 计数。
- next_counterexample 只能在新 NOT_DISCHARGED 计数为 0 时为 0，非零时为 1。

它们不是可任意赋值的外部新增条件：给定合法计数后聚合三元组唯一确定。具体判定守卫使用状态计数，不靠自由选择聚合值放行。
参数保留使现有 F0 管线可以直接检查关系，无需引入条件整数表达式或带量词的 witness 可行性编码。

具体分支为：

1. 有效上下文、构建成功、清单完整、T>0 且七个非 SMT 计数全部为 0 → PASS。
2. 有效上下文且 NOT_DISCHARGED 计数>0 → FAIL，即使还存在其他未决状态或清单不完整。
3. 上下文失效，或无反例且任一其余 PASS 条件不成立 → INCOMPLETE。

新计数域与聚合约束蕴含 M0 的 n≥0、0≤d≤n，以及存在反例时 d<n；分支守卫必须进一步蕴含原守卫。
M1 还有具体 PASS/FAIL/INCOMPLETE 的充分条件，不通过禁用成功分支来空洞满足安全性。
计数来自本轮分类、每条义务恰有一种状态、完整清单以及六项条件的计算仍须由实际流程保证。本模型不证明分类器、哈希/版本检查、Rossi/编码器/求解器的普遍正确性或 Rust Gate 实现。

## 3. 失效语义与未建模内容

`invalidate REFINES invalidate` 仅将 fresh_flag=0、decision=2；八个计数保留本轮旧观察，与冻结 M0 保留 n/d/反例旧观察的语义一致。
`stale_count` 统计输入观察中的 STALE 项，不是“失效后发布报告已经全部重标 STALE”的结果。
保留旧计数不能授权 PASS/FAIL；失效上下文必须 INCOMPLETE。
SPEC 的报告重标、独立错误诊断、文件 I/O、义务身份清单以及真实调用顺序仍不由此模型证明。若另建发布报告的状态向量，应与此原观察向量区分并保持抽象对应。
不声明终止、公平调度或没有死锁的完整 Event-B 语义已经证明。

## 4. 实际 PO 类别与证明范围

Rossi 严格静态检查通过，重新 POG 的 MODEL-008 项目实际包含：

| 组成 | INV | GRD | SIM | 合计 |
|---|---:|---:|---:|---:|
| 原样 M0 | 96 | 0 | 0 | 96 |
| M1 | 158 | 16 | 0 | 174 |
| 全项目 | 254 | 16 | 0 | 270 |

270 条均为 SMT_DISCHARGED；没有跳过未解或不支持项，也不将原 M0 的 96 条计为新增精化义务。
16 条 GRD 是真实生成的精化守卫强化义务，M1 的 gluing INV 检查初始化和事件后的状态对应。
当前 Rossi 对这组确定性抽象赋值没有生成独立 SIM/SEQ/FIS 条目；这些类别不能被虚报为已证明。
确定性抽象后值代换后的 gluing INV 是本次动作对应检查的可见证据；结论限于当前 POG 实际生成的义务，不声称完整 Event-B 所有可能语义义务均已覆盖。
所有类别、ID、前提、目标与状态以真实报告/原始 `.bpo` 为准。

## 5. 非空性、见证与错误精化负例

任务专用 Rust 检查器复用现有类型化 PO loader、编码器和求解器：完整保留 H 与类型，只把查询目标改为 typed false，检查 H∧¬false 的 SAT。
它处理全部 270 条当前真实 PO，另有 27 个带明确抽象/具体初态或 PASS 状态和输入参数的事件见证，全部 SAT；追加 typed false 的矛盾控制为 UNSAT。
见证覆盖八种单状态、零义务、反例与六种未决状态并存、四项上下文失效优先、构建/清单失败，以及从 PASS 执行 invalidate。
这些 SAT 查询不是模型证明 discharge，不修改原报告；通用 ASSUMPTION_CONSISTENCY_NOT_ESTABLISHED issue 保留原样。只声明这些实际前提与指定见证的结果。

隔离错误精化仅删除 PASS 中 `next_unsupported=0` 守卫，M0 和正式 M1 原样保留。
实际验证返回 FAIL/exit 1：270 条中 267 已解，以下三条 NOT_DISCHARGED：

- `m1::assess_pass/case_all_discharged/GRD`
- `m1::assess_pass/other_incomplete/INV`
- `m1::assess_pass/pass_all/INV`

这是“不支持结果被错误允许进入模型 PASS”的精化负例，不能与 SMT 编码器自身的 UNSUPPORTED 状态混淆，也不替代 T38 的 Rust 错误实现检验。

## 6. 证据与冻结

实际产物：

- [完整正例报告](../../evidence/examples/P5-T37-MODEL-008-report.json)
- [错误精化负例报告](../../evidence/examples/P5-T37-unsupported-mutant-report.json)
- [完整前提与具体见证 SAT 检查](../../evidence/examples/P5-T37-refinement-checks.json)
- [命令、哈希及统计索引](../../evidence/examples/P5-T37-evidence.json)
- [原始源码、POG、SMT 与输出归档](../../evidence/examples/P5-T37-artifacts-v1.tar.gz)

证据采用 P5-T37 前缀，Rossi/CLI 原始项目文件名在归档内部保持原样；完整报告不改写路径和 issue。历史 JSON 不授权新的 PASS。
M1 已在技术验收、独立复核通过并获得用户明确操作批准后钉入基线；M0 哈希和 MODEL-007 映射保持。
此次冻结仅增加 m1.eventb 哈希与 MODEL-008 的 M0+M1 源集合，未刷新 M0、未钉整个 models.json、未修改策略。人类批准的是具体写入操作，模型内容由 Agent 技术复核。
