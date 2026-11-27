# MODEL-007 — Gate 抽象 M0

- **Baseline**: frozen（已按 T36-PIN 的明确操作授权钉入批准基线）
- **Technical review**: 结论与证据见 `tasks/T36-results.json`；不请求人工模型内容批准。
- **Task**: T36；父 INT：INT-003 I-01…I-08、S-01/S-02/S-03；父 SPEC：SPEC-003 §3/§5/§8.1。
- **Source**: `m0.eventb`；`MODEL-007: ["m0.eventb"]` 映射保持。T37 新增的 M1 / MODEL-008 见 [MODEL-008.md](MODEL-008.md)，不改变本 M0 源码。
- **Scope**: 当前判定的抽象计数和条件，不依赖 Rust Gate 的判定代码。模型 PO 与源码测试分列。

## 1. 状态与抽象关系

`required_count = n` 是**被 Gate 判定对象**的必需义务数量，不是本 M0 自身的 96 条证明义务。
`discharged_count = d` 是其中已解的数量；`counterexample` 为 0/1，表示本轮观察中是否存在 `NOT_DISCHARGED`。
六个条件 `baseline_ok / policy_pinned / versions_match / evidence_fresh / build_ok / inventory_complete`
以整数 0/1 表示布尔值。`verdict` 使用规范的退出码：0 PASS、1 FAIL、2 INCOMPLETE。
计数没有人为上限；没有引入集合、量词或新 SMT 理论。

为连接 SPEC §8.1 的集合语义，显式给出本模型使用的抽象关系：

- R 为有限必需义务集，D 为已解子集，C 为反例子集；D⊆R、C⊆R、D∩C=∅。
- n=|R|、d=|D|，`counterexample=1` 当且仅当 C 非空。因此 0≤d≤n，存在反例时 d<n。
- 在此有限集合对应关系下，n>0 且 d=n 对应必需集非空且 D=R；即每一条必需义务都已解。
- `inventory_complete=1` 必须由外部完整枚举保证，包含缺失、重复和身份一致性检查。此模型不证明枚举器正确，也不借计数掩盖这些检查。

这是计划 T36 指定的**基数抽象**：集合及子集的身份信息通过上述关系说明，不在 Event-B 状态中增加集合变量。
96 条模型 PO 证明的是该抽象下的整数性质；有限集合到计数的对应关系及实际报告到集合的构造没有在这里另做机器证明。
这项条件必须随证明结论保留，不能将 `d=n` 单独当作任意报告已覆盖全部义务的证明。

## 2. 外部条件的来源与限制

| 抽象条件 | 必须由实际验证流程提供的事实 | 本 M0 没有证明的内容 |
|---|---|---|
| `baseline_ok` | SPEC §1.2 全部已钉文件和模型映射检查成功 | 基线解析、路径查找与哈希实现正确 |
| `policy_pinned` | 选定策略的路径和字节被同一基线钉入 | 默认/显式策略加载及别名处理正确 |
| `versions_match` | SPEC §1.1 两项完整版本首行精确匹配 | 工具查询、字符串比较和错误处理正确 |
| `evidence_fresh` | 起始基线、策略、manifest、模型与 PO 在发布前仍绑定有效 | 快照、复查及并发保护正确 |
| `build_ok` | 当前模型的实际 POG 构建成功 | Rossi/SMT 编码器/求解器的普遍正确性 |
| `inventory_complete` | 完整枚举当前全部义务并核对身份/数量 | 检测漏项、重复、损坏及零义务的源码正确性 |

集合/计数/反例标志也要求实际聚合来自本轮单一状态的义务，不得由 Agent 口头赋值。
这些输入是模型接口假设，不是模型证明会自动变真的事实。模型可以推导“假设条件成立时判定安全”，不能证明实际程序确实执行了这些检查。

## 3. 事件与判定优先级

INITIALISATION 设置 n=d=0，所有标志为 0，判定为 INCOMPLETE。
三个 `assess_*` 事件原子地接收一组完整的新观察值，不复用前次判定。
每个事件都校验非负计数、d≤n、0/1 条件以及反例与全解不能并存；分支守卫为：

1. `assess_pass`：有效上下文、构建成功、清单完整、n>0、d=n。
2. `assess_fail`：有效上下文且存在反例；即使清单尚不完整也依规范先 FAIL。
3. `assess_incomplete`：上下文失效，或无反例且任一其余 PASS 条件不成立。

这些守卫在上述输入域上覆盖全部情况，PASS 与 FAIL 的有效上下文均要求四项基线/策略/版本/证据条件为 1。
`invalidate` 使 `evidence_fresh=0`、`verdict=2`，因此先前 PASS 不能在失效后保持。
失效后 n/d/反例标志可保留本轮旧观察，作为无授权效力的历史值；它们不是失效后新报告的状态统计。
规范要求的“报告义务全部改标 STALE”、独立诊断及文件交付未在此建模，属于后续模型/源码工作。

模型还明确 PASS 和 FAIL 的充分条件，避免用“永远 INCOMPLETE”空洞地满足安全性。
不声明事件调度公平性、终止性、逐条解析/求解算法或操作系统取消行为已经得到证明。

## 4. 不变量追溯

| INT / SPEC 要求 | M0 不变量 | 对应关系 |
|---|---|---|
| I-02、S-01；§5 PASS 非空 | `pass_nonempty` | PASS ⇒ n>0 |
| I-02；§5 全部已解 | `pass_all` | PASS ⇒ d=n；解释为全部义务须满足 §1 的集合对应关系 |
| I-02；§5 构建/清单 | `pass_build_inventory` | PASS ⇒ 两个标志均为 1 |
| I-01/I-02/S-02；§5 有效条件 | `pass_context` | PASS ⇒ 基线/策略/版本/证据有效 |
| I-04；§5 FAIL 有反例 | `fail_counterexample` | FAIL ⇒ `counterexample=1`，存在性来自 §1 对应关系 |
| I-04；§5 FAIL 上下文 | `fail_context` | FAIL ⇒ 有效本轮上下文 |
| I-03/I-04；§5 失效优先 | `invalid_incomplete` | 任一前置/证据条件失效 ⇒ INCOMPLETE |
| G-A/G-B/G-C；§5 完整三值判定 | `pass_sufficient / fail_sufficient / other_incomplete` | 相应输入条件强制对应结果 |

其余不变量固定计数域、0/1 编码、判定域及反例与全解的互斥。
本 M0 不含具体义务 ID、八状态逐项分类、版本字符串或路径；T37 的八状态计数精化单独记录在 [MODEL-008.md](MODEL-008.md)。
G-D/G-F/G-G/G-H/G-I/G-J 的实际检查、理由、产物隔离和 I/O 行为不因这些抽象标志而被证明。

## 5. 实际验证与非空性

- `rossi validate --deny-warnings models/gate/m0.eventb`：exit 0，严格静态检查通过。
- 现有 `intentower verify --model-id MODEL-007` 重新 POG：96 条真实 PO，96 条 `SMT_DISCHARGED`，exit 0。
- PO 分布：INITIALISATION 21、assess_pass 21、assess_fail 21、assess_incomplete 21、invalidate 12。
- `t36_premise_consistency` 从这些真实 `.bpo` 加载完整类型化前提，保持全部前提和类型，仅将目标改为 false，复用现有编码器形成 H∧¬false 查询。96 组前提均 SAT；不把这些 SAT 查询记作已解 PO。
- 同一管线额外检查 12 个明确的初始化/参数见证，覆盖三个分支、边界及从 PASS 执行 invalidate，均得到 SAT。见证和模型 PO 分开记录。
- 给一组前提追加类型化 false 的反矛盾控制得到 UNSAT，不能将其当成目标模型的证明。
- 隔离变异仅删除 `assess_pass` 的 n>0 守卫：仍生成 96 PO，94 已解、2 `NOT_DISCHARGED`，exit 1。失败点为 `m0::assess_pass/pass_nonempty/INV` 与 `m0::assess_pass/other_incomplete/INV`。正式模型不改。

主验证报告的通用 `ASSUMPTION_CONSISTENCY_NOT_ESTABLISHED` issue 保留原样。
本任务额外检查的是这 96 组实际前提与指定见证，不声称任意模型或编码器的前提一致性都已建立。
变异检验针对模型守卫，不替代 T38 的 Rust 故意错误实现检验。

## 6. 证据与复现

证据采用 ADR-0003 的 `P5-T36-` 前缀；Rossi/CLI 内部项目文件保留工具原始名称，整体封装到前缀归档中。
汇总与文件哈希见 [P5-T36-evidence.json](../../evidence/examples/P5-T36-evidence.json)，原始产物见 [P5-T36-artifacts-v1.tar.gz](../../evidence/examples/P5-T36-artifacts-v1.tar.gz)。
正例、变异负例和前提查询的原报告分别为 [MODEL-007](../../evidence/examples/P5-T36-MODEL-007-report.json)、[zero-po-mutant](../../evidence/examples/P5-T36-zero-po-mutant-report.json)、[premise-consistency](../../evidence/examples/P5-T36-premise-consistency.json)。
归档包含正例和负例的原报告、PO/SMT、源快照、前提/见证查询及命令输出；原报告不改写路径或 issue。
报告中的原工作目录是实际运行位置，归档是历史证据，不能拿旧 JSON 授权新的 PASS。
可在任意新目录重新验证当前源文件，并对新生成的 `.bpo` 项目运行任务专用检查器：

```sh
timeout 150s ./target/debug/intentower verify --model-id MODEL-007 --policy project.json --out /tmp/t36-new-run models/gate
timeout 90s cargo build --locked --offline --example t36_premise_consistency
# 将 <new-pog-project> 替换为本次新生成的 model-007 项目目录；输出目录必须不存在。
timeout 150s ./target/debug/examples/t36_premise_consistency <new-pog-project> /tmp/t36-new-premises
```

本任务未修改已有保护文件、验证器生产逻辑或依赖，未运行完整源码套件，未建立代码级正确性证明。
MODEL-007 已在 T36-PIN 操作获批后钉入基线；执行记录见 `tasks/T36-results.json`。
