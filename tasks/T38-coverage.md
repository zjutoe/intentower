# T38 — 需求与源码测试映射（R8）

Parent: INT-003 I-01…I-08 / S-01…S-05；SPEC-003 §6/§6.3/§8.2。
R8 已获用户明确裁定并回填 INT；实现及限定修复已通过独立复核。用户批准 T38-R1-PIN 后已完成实际文档重钉与真实工作区检查，结果见 `tasks/T38-R1-results.json`。
`tasks/T38-results.json` 记录每次实际命令、退出码、失败/修正与剩余检查。
下列 `t38_*` 名称位于 `crates/intentower-cli/tests/t38_gate_boundaries.rs`。
历史初轮：193 项通过的运行过滤了整个 inventory 表；当时单跑先过 zero/missing，随后 duplicate 失败，corrupt/absent 未执行。这些旧结果保留在 P5-T38-* 证据中。
当前 R8：合法 schema 报告的四类 inventory 负例与重复独立诊断分开验收，候选状态无过滤 Rust 202/202、Python 88/88，三处错误 Rust 实现被检出。获批实际重钉后，真实工作区 baseline 检查通过（9 hashes / 5 model IDs），无过滤 Rust 202/202；执行记录见 `evidence/examples/P5-T38-R1-pin-execution.json`。

## B-01…B-18

| Spec | 代码检查 / 实际覆盖与限度 |
|---|---|
| B-01 零 PO | `t38_inventory_faults_are_incomplete_and_reports_remain_valid`：真实合法空 context 重新 POG，CLI INCOMPLETE；纯 judge 空列表另在 `t38_all_statuses_and_po_preconditions_have_explicit_verdicts` |
| B-02 缺失 | 同一 inventory CLI 测试故意制造 raw/typed 枚举分歧，得到 MISSING_PO；这是错误注入，不声称真实 Rossi 静默丢 PO。原 count_mismatch 单测保留 |
| B-03 重复 | `t38_r1_duplicates_keep_each_observation_and_previous_report`：复制真实 sequent，退出2，独立诊断保留全部出现次数/原ID/相异状态，旧正式报告不变；诊断被所有正式报告消费者拒绝 |
| B-04 不可解析 / 无 BPO | 原 inventory 负例保留；当前 CLI 参数表含 zero/missing/corrupt/absent，已在无过滤运行全部执行通过；重复场景独立测试 |
| B-05 过期 | `t38_input_drift_outranks_even_a_real_counterexample`：源/PO 漂移与真实反例组合均 STALE；原 Python GateIsolation 保留 |
| B-06 工具错误 | `t38_solver_failures_build_failure_and_missing_source_never_pass` 明示求解器错误注入；原 `solver_diagnostics.rs` 实际错误流/报告消费者用例通过 |
| B-07 unknown | 同一 CLI 参数表注入 unknown；完整纯判定表同时覆盖 |
| B-08 timeout | 同一 CLI 表实际触发被监管求解器期限；Python 原每工具/嵌套期限与取消用例保留 |
| B-09 unsupported | CLI 表注入工具 unsupported；原 typed encoder 与真实 F0 外模型测试保留，不扩展理论 |
| B-10 反例 | 原 `cli_gate::gate_exits_one_for_the_wrong_concrete_event` 用真实模型/求解器 FAIL/1；新漂移表同时用真实错误初始化验证失效优先 |
| B-11 反例+未决 | 纯参数表与原真实 MODEL-002 CLI 用例保留；有效上下文仍 FAIL/1 |
| B-12 构建失败 | 新 CLI 表明确注入 Rossi 非零，检查 build_ok=false；原 nested timeout 实际无效模型用例保留 |
| B-13 缺工具 | 原 `test_missing_tools.py` 全部错误诊断/未执行阶段/旧报告保留断言；夹具新增有效 Gate 前置条件 |
| B-14 缺源 | 新 CLI 表删除指定源，检查 INCOMPLETE、build_ok=false，理由点名 m.eventb |
| B-15 伪造历史 PASS | 原 `cli_gate::a_report_is_never_an_input_to_the_gate` / policy planted-report 用例保留；新 preflight 旧报告保留用例确认本轮不沿用旧 PASS |
| B-16 残留产物 | 原 GateIsolation 并发与历史产物隔离、policy weakened-model 测试保留；新代码继续独占运行目录 |
| B-17 全解+重复 | 与 B-03 同一诊断分支，两次 SMT_DISCHARGED 仍退出2；raw/source/PO/context漂移及相异逐次状态另有组合回归，旧报告保持 |
| B-18 真实 F0 外精化 | 原 gate_policy 与 cli_gate MODEL-001 用例保留，真实 UNSUPPORTED 点名义务，不以模型证明代替实现测试 |

## R4 前置与上下文

| SPEC-003 §6.3 | Rust 检查 |
|---|---|
| 缺/错基线、已钉文件缺失/不可读/改变、ID 删改 | `t38_baseline_and_policy_preconditions_stop_before_proof`；验证不创建 POG、不调用求解 |
| 默认/显式策略、未钉与同字节不同文件 | 同上；`t38_valid_candidate_and_verify_isolation` 记录默认策略哈希，旧 cli_gate 显式已钉策略回归保留 |
| 版本配置缺失/类型错误/空/不支持工具键 | `t38_policy_version_configuration_is_strict`，在任何版本查询之前拒绝 |
| 查询失败/超时/空首行，精确大小写/后缀/构建锁 | `t38_versions_match_exactly_and_keep_actual_failure_status` + 原 MissingTool 流捕获；成功但不匹配保留 exit_code=0 |
| 首行首尾空白 | 同一测试的真实工具包装正例，只改版本输出周围空白，不伪造证明结果 |
| 基线/策略漂移，即使替代基线有效或已有真实反例 | `t38_input_drift_outranks_even_a_real_counterexample`，按起始基准保留完整清单并全标 STALE；两种替代基线另经真实 baseline CLI 检查可通过 |
| manifest 改变/删除，含未钉 ID 改动 | 同一漂移表；ID 选择与 manifest 哈希来自同份起始字节 |
| 输出覆盖基线（直接/软链/硬链/诊断别名） | `t38_output_must_not_replace_baseline_through_any_alias`，调用工具前拒绝；原 OutputAlias 其它输入/晚期冲突回归保留 |
| 未钉候选允许验证 | `t38_valid_candidate_and_verify_isolation`，MODEL-099 正例不写 baseline |
| 有效 PASS/FAIL 与优先顺序 | 新有效候选、原 MODEL-004/002 CLI 与纯参数表；漂移优先于原 NOT_DISCHARGED |
| verify 隔离 | 同一测试删除基线/默认策略并改变报告版本首行后，verify 仍按 SPEC-001 完成；不增加 Gate 锁 |
| 最终交付错误 | `t38_report_delivery_errors_exit_two_without_a_pass_summary`：Gate/verify 写入失败返回 2，不 panic 或打印 PASS 摘要 |

## 故意错误实现（S-04）

`tests/t38_check_mutants.py` 在隔离源码副本中实际编译三个 Rust 变异：移除非零 PO 条件、跳过版本匹配、跳过起始基线拒绝。
每个变异都用同一份 T38 测试与原实现 control 对照，原实现 exit 0，变异测试 exit 101 且命中预期断言。
编译失败不计作检出；源码/编译命令/输出与前后 hash 留证。实际仓库生产源码保持。

## R8 已裁定：重复 PO 的可观察报告契约

SPEC 要求保留所有义务的原 ID/状态，schema 1.0 又无条件禁止重复 ID。实际产物证明该冲突，不是猜测。
现有 DUPLICATE_PO issue 不保留逐次次数/状态，不能代替完整清单；不静默去重、改总数、拼接虚假 ID 或放宽 schema。

用户原文：「裁定：退出 2，在独立失败诊断中保留逐次原始清单，保留旧正式报告」。已回填 INT-003 Q-07/§7.1，并派生 SPEC-003 R8。
`gate_inventory_failure` 诊断不是 schema1.0报告；逐次 raw 数据在任何 freshness 改写前捕获，当前状态另列。重复中的原 NOT_DISCHARGED 也不授权正式FAIL；正常唯一ID清单的反例优先不变。

## 证据边界

本任务不改模型、不生成 Rust 源码证明。T37 的 270 条模型 PO 与本任务测试/变异结果分列。
所有基线/策略夹具只作用于临时测试目录。实际 baseline 按用户明确批准的 T38-R1-PIN 操作仅更新 INT/SPEC 两条钉值；原模型、模型映射、策略和旧证据保持。INT/SPEC 仅按本轮用户裁定回填与派生，批准身份、日期及旧记录不改写。

## 独立复核发现与修复轨迹

1. 起始基线中的普通文件换成 FIFO 后，新增预读会阻塞，未保留原 baseline 检查的普通文件边界。
2. 预检失败分支没有成功上下文的完整已钉路径保护集，诊断可覆盖另一已钉文件或已钉 ID 的 manifest；软/硬链接同样须保护。
3. 失效重判重新构造 Decision，丢弃原构建错误 reasons，导致“构建失败+基线漂移”时原工具 stderr 消失。

初轮按两轮修正限制交回审阅；本轮在用户裁定和两路 Codex 审阅后执行有界 R1-A/R1-B。三项已修复；R1 追加的一个普通文件边界 finding 经修正1覆盖 manifest首次读、源快照、PO采集和末期复读，最终两路accept。旧needs_review记录不改写，最终记录见 P5-T38-R1-*。

R1 新增定向覆盖：12种已钉输入/其它manifest别名与失败策略组合；baseline/policy/approved文件首尾FIFO；实际manifest/source/PO先读与复读5子例；构建原stderr+drift；重复诊断写入失败/晚期别名；重复原始行相异状态/完整detail跨两层STALE保留。
