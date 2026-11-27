# JUDGE-DRIFT — 验证 Gate 已检测到的失效如何传到正常返回值

父意图 [INT-005 I-01、I-02](../docs/INT-005.md)，父规范 [SPEC-005 §1–3](../docs/SPEC-005.md)。本任务从 A（整理时）或 B（最后复查时）已记录失效开始，检查生产路径正常返回的 `Decision.verdict`。允许编辑本记录和[本次证据目录](../evidence/experiments/JUDGE-DRIFT/)；变异仅在临时副本中执行。

验收要求：给出全域推导，区分仅 A、仅 B、两处同时发现和两处均未触发；覆盖空清单、反例和未决项共存、复查失败，以及诊断数据与当前条目的分离。重放真实错误版本，核对观察到的返回值。保留来源版本、查询、外部契约、人工连接及非作者审阅记录。文件系统检测的完备性和 CLI 报告交付沿用 INT 所划的边界。

## 验证结果

只要 A、B 中至少一处已检测到失效，Gate 正常返回的 `Decision.verdict` 就是 `Incomplete`。结论覆盖任意可表示长度、八种先前 PO 状态的任意排列及两种布尔标志的所有组合。证明使用数学自然数作状态计数，对长度没有人为设置上限。

| 反例查询 | 结果 | 检查内容 |
|---|---|---|
| 空前缀，A 和 B 各自的追加一步 | 3 项 UNSAT | 空清单仍为空。追加任意一个原始状态时，失效分支将该位置计入 Stale，未触发分支保留原状态；已处理前缀的其他条目保持原归纳关系 |
| 仅 A、仅 B、两处均发现 | 3 项 UNSAT | 对任意原始八桶，A 失效后 B 直接返回时保留重判值；B 失效时用归一化后的当前条目重判，先前的 PASS 或 FAIL 无法恢复 |
| 两处均未发现 | 1 项 UNSAT | 经过 A 正常判定路径的结果与使用原条目、原标志的 `judge` 一致；B 的未触发分支原样返回收到的决定 |

**源代码怎样与归纳连接。** 在版本 `a51a028b27689139e17636a36a0b6dd6fb692183`，探针按源码哈希提取 A 的检测后分支至 `build_and_verify` 返回，以及 B 的检测后分支至 `finish` 返回。探针调用原库的 `mark_stale` 与 `judge`。每个版本分别检查空清单和八种单条输入、四对构建与完整性标志；在 B 还独立赋予传入决定三种枚举值，以区分返回旧值与重判值。[投影生成器](../evidence/experiments/JUDGE-DRIFT/projection.py) · [Rust 探针](../evidence/experiments/JUDGE-DRIFT/projection.rs)

从单条转移推广到所有长度还使用了对固定源码的人工核对：两个触发分支都遍历同一个当前向量的每个可变位置，循环体只修改该行。原版 `mark_stale` 在正常返回前无条件将状态写为 `Stale`，先前状态、ID、详情及失效原因的内容均不控制这一写入。未触发的 A 不改行，未触发的 B 直接返回。两阶段的 `judge` 均消费当前行；补回诊断行、输入、清单问题和理由时没有改写新 verdict。Gate 的 `run_with` 固定 `retain=false`，外层只填充证据目录，随后 Gate 主调用把同一个决定送入 `finish`。B 单独触发的正向查询还允许传入任意三值，因此包括构建早退后只在 B 检出失效的路径。[A 与行更新](../crates/intentower-cli/src/gate/policy.rs) · [B 与返回字段](../crates/intentower-cli/src/gate_context.rs) · [Gate 调用处](../crates/intentower-cli/src/main.rs)

有了逐位置转移，任意清单经失效处理后只可能为空或全为 Stale。归纳检查器重跑 JUDGE-FULL 的源码侧检查并与其历史证据逐字节比对，仅复用纯函数关于候选反例、非空和全已解的分类性质。两种清单都只能得到 Incomplete。这里比较的是 MODEL-008 `invalidate` 所写的 `decision = 2`；该事件另将 `fresh_flag` 置 0，保留八桶计数。本次未把要求新鲜证据的整套模型对应定理用于失效输入，也未重新生成 Event-B PO。[全域检查器](../evidence/experiments/JUDGE-DRIFT/check.py) · [完整查询与结果](../evidence/experiments/JUDGE-DRIFT/proof.json)

## 负对照与真实路径回放

在临时项目中，A 由验证期间新增本轮 PO 产物触发，B 由删除所选 manifest 后复查无法重读触发。两事件可以单独或同时出现。记录点包括两个信号、每次真正传入 `judge` 的状态以及 `finish` 返回后读到的 verdict。原版 8 次 CLI 回放覆盖无漂移 PASS / FAIL、原全已解、有候选反例且含未决项、仅有未决项。已解与候选反例来自真实 cvc5；指定未决行的 `unknown` 是显式注入的求解器响应。

| 临时源码变异 | 同一判定契约的反例查询 | 实际返回字段 |
|---|---|---|
| A 跳过候选反例行；B 未发现失效 | SAT，输入含 NotDischarged 与 Unknown | A 交给 `judge` 的两行为 NotDischarged、Stale；B 原样返回 **FAIL** |
| B 完成重判后恢复旧 verdict；仅 B 发现失效 | SAT，输入全已解、两标志为真 | B 交给 `judge` 的当前行全部为 Stale，却返回 **PASS**；随后报告校验拒绝，CLI 退出 2 |

后一变异的反例直接见于观测点；最终进程退出码不能代替该字段。第二个 SMT 见证使用一条已解行，CLI 使用两条已解行，均满足相同的触发条件。变异及插入观测点的位置、完整状态流见[回放程序](../evidence/experiments/JUDGE-DRIFT/replay.py)与[回放记录](../evidence/experiments/JUDGE-DRIFT/replay.json)。

## 复现与边界

在仓库根目录运行以下命令。环境为 x86_64-unknown-linux-gnu，rustc/cargo 1.99.1、Rossi 0.2.3、cvc5 1.4.2。前两条输出分别对应 `proof.json` 和 `replay.json`。

```sh
python3 -B evidence/experiments/JUDGE-DRIFT/check.py
python3 -B evidence/experiments/JUDGE-DRIFT/replay.py
timeout 120 cargo test --locked --offline -p intentower-cli --test t38_gate_boundaries -- --exact \
  t38_r1_drift_keeps_original_failed_export_diagnostics \
  t38_r1_raw_duplicate_rows_survive_both_freshness_layers
```

全域推导沿用已接受的向量逐位置遍历、空性及纯 `judge` 的库契约；可变遍历中的每次实际状态赋值由固定函数体核对。对库和编译工具正确性的信任、正常返回的限制与 [INT-004 D-01](../docs/INT-004.md) 及 [JUDGE-FULL](TASK-JUDGE-FULL.md) 一致。诊断写入、进程退出、判断哪些文件系统变化能够被发现、资源耗尽和终止性没有纳入全域结论。重复 ID 的独立拒绝沿用 Q-07。

三条复现命令均退出 0；两项既有回归分别核对构建失败后的诊断和重复 ID 的原始逐次观测。现有基线检查退出 0。

**独立复核。** 非作者 `drift_independent` 重跑两个程序，输出与冻结证据逐字节一致。另用真实 A/B 分支、刻意与当前行不同的原始反例、长度为 0、1、2、3、17、257 的清单及各标志组合运行 768 例，返回值、当前行与诊断行均符合预期。复核还核对了固定版本标准库 `&mut Vec` 到切片可变迭代器的连接、生产调用与两处返回点，以及模型失效事件的判定赋值。没有发现需人类裁定的新信任前提。

```yaml
task_id: JUDGE-DRIFT
status: done
changed_files: [tasks/TASK-JUDGE-DRIFT.md, evidence/experiments/JUDGE-DRIFT/check.py, evidence/experiments/JUDGE-DRIFT/projection.py, evidence/experiments/JUDGE-DRIFT/projection.rs, evidence/experiments/JUDGE-DRIFT/proof.json, evidence/experiments/JUDGE-DRIFT/replay.py, evidence/experiments/JUDGE-DRIFT/replay.json]
commands_run: ["见复现命令、运行结果与独立复核"]
acceptance: ["passed：全域传播、三种触发组合及无触发对照", "passed：两种源码变异在返回字段重现", "passed：诊断边界与独立复核"]
proof_obligations: {status: applicable, total: 7, discharged: 7, not_discharged: 0, unknown: 0, unsupported: 0}
remaining_risks: ["全域结果依赖已披露的代码到归纳的人工核对、标准库契约及工具链；仅覆盖已检测失效后的正常返回"]
intent_or_spec_changed: false
next_task_suggestion: "分批提交 INT-005、SPEC-005 与本任务证据，并从干净检出复现"
```
