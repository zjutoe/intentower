# INPUT-RECHECK — 从已记录输入的复查到 Gate 最终判定

父意图为 [INT-006 I-01、I-02](../docs/INT-006.md)，按 [SPEC-006 §3](../docs/SPEC-006.md) 验收。允许编辑本记录和 [INPUT-RECHECK 证据目录](../evidence/experiments/INPUT-RECHECK/)。输入包括两处生产复查、生产摘要函数、[事前验收场景](SPEC-006-independent-review.md)和从 A/B 已失效处开始的 [JUDGE-DRIFT](TASK-JUDGE-DRIFT.md)。

验收要求为两处同条目比较、任意长度归约、已有信号的保留以及与正常返回判定的衔接。应分别运行首中末唯一异常、空清单、全匹配和组合用例，区分局部信号与最终判定，提供可重放的负对照和非作者技术复核。

## 生产代码与归纳的连接

版本 `565b2f97e34ec318954f6b9436d16bb88374bba0`。A 与 B 的 `read_regular` 均从当前条目的路径重读。成功分支将返回的字节传给同一个生产摘要函数，与当前借用条目的原记录值比较。读取错误直接进入错误分支。摘要和记录值可以任意，证明只用到比较结果。字段来源和分支依赖由人工核对；归纳检查器使用编译后的生产片段在这些分支上观测到的原因数增量。[A](../crates/intentower-cli/src/gate/policy.rs) · [B](../crates/intentower-cli/src/gate_context.rs) · [生产摘要函数](../crates/intentower-cli/src/gate/provenance.rs)

| 位置 | 对任意前缀的归纳关系 | 与下游的连接 |
|---|---|---|
| A · `changed_inputs` | 新收集的原因列表非空，当且仅当前缀中有条目摘要不符或重读失败。每次闭包只读当前条目，匹配返回 `None`，异常返回一个 `Some`。 | 调用方在同一列表尾部追加产物重新枚举的问题。最后任一来源非空即进入 A 失效分支。 |
| B · `GateContext::finish` | 原因列表非空，当且仅当进入循环时已有原因，或前缀内至少一个条目异常。匹配分支不写列表，另外两个分支各追加一条。 | B 的本地列表为空时直接返回传入决定；其中可以已有 A 的失效判定。非空时进入 B 失效分支。 |

每处各有空前缀和追加一项两条反例查询。追加查询允许任意先前原因数、任意符合归纳关系的前缀、任意一次读取成功与否及摘要比较结果。在错误分支，摘要比较变量取任何值都不影响结论。第五条查询将两处循环的出口分别对应到下游接收的布尔信号，包括 A 的后续追加和 B 的起始原因。归纳按任意有限长度成立，覆盖能正常返回的可表示清单。原因数是数学计数；资源耗尽和终止性未纳入性质。[归纳查询生成器](../evidence/experiments/INPUT-RECHECK/verify.py)

从生产代码推广到任意长度使用 [INT-004 D-01](../docs/INT-004.md) 已接受的逐位置遍历、过滤收集和向量空性语义。另对照本机 rustc 1.99.1 自带的标准库源码：`core/bool.rs:65` 将真、假分别映为 `Some(f())`、`None`；`core/iter/adapters/filter_map.rs:35` 对 `Some` 归约并让 `None` 保留累积值；`alloc/vec/mod.rs:995,1027` 的 `push` 在正常返回时向末尾写一项并增加长度。`String` 对其字节向量派生相等比较，`Vec` 委托切片比较（`alloc/string.rs:350`、`alloc/vec/partial_eq.rs:15`、`core/slice/cmp.rs:19`）。工具检查归纳式；将这些固定源码语句解释为其中的转移仍依赖上述人工连接、编译器和库。

两处信号的组合使用 [JUDGE-DRIFT](TASK-JUDGE-DRIFT.md) 在同一生产源码上的结论。只要 A 或 B 触发，本轮正常返回的 `Decision.verdict` 就是 `INCOMPLETE`。若 B 单独触发，该结论也允许任意传入判定。两处都没有新增失效时，判定仍取决于原来的 Gate 条件。

## 实测与复现

原版探针在临时目录中读取真实文件，初始摘要由 Python 的 `hashlib.sha256` 按各条目的原始字节独立生成。首、中、末各放一个摘要不符或缺失文件，两处局部原因数都由 0 变为 1。两个条目的文件内容互换时，两项各贡献一条；文件缺失与摘要不符共存时也得到两条。共覆盖 S01–S13，分开两种已有信号来源并加入仅 B 删除末项的见证后为 16 组。计数用来辨别漏掉某个位置；对外承诺只依赖原因列表是否非空。[生成器与场景](../evidence/experiments/INPUT-RECHECK/probe.py) · [Rust 探针](../evidence/experiments/INPUT-RECHECK/probe.rs)

探针在 A 使用真实新增的 `.bpo` 来提供另一个失效来源。B 从循环起点注入已有原因：生产调用先把上下文输入和 manifest 加入清单，再将 `starting.problems` 每项映为一条原因。因此空序列是 B 循环的零步检验；完整的 B 入口一定先追加 manifest。有限探针的正常路径使用一条已解行和两个真标志，所以无失效对照得到 `PASS`。

| 同一组真实文件的重读 | 原版片段正常返回 | 临时错误版本正常返回 |
|---|---|---|
| A 读到内容已改变，B 前恢复原文（S11） | A 新增一条原因，B 没有新原因，最终 `INCOMPLETE` | A 改为取记录摘要与自身比较，两处均无原因，最终 `PASS` |
| A 全部匹配，B 前删除末项 | A 返回 `PASS`，B 新增一条原因，最终 `INCOMPLETE` | B 忽略重读错误，最终 `PASS` |

运行以下命令均退出 0。第一条的标准输出对应 [proof.json](../evidence/experiments/INPUT-RECHECK/proof.json)，SHA-256 为 `e8161ff27d6149eabdbbf79beaeb5260fd2e035dc69e3e6bd7adc5396d4f42d9`。5 项新查询均为 `unsat`，重跑的 JUDGE-DRIFT 与既有证据逐字节一致。负对照观察的是生产片段实际返回的判定枚举。单独的 CLI 回归在求解期间改写已记录的 PO 产物，核对了真实报告中的 `INCOMPLETE`、6 条 `STALE` 和退出码 2。

```sh
timeout 600 python3 -B evidence/experiments/INPUT-RECHECK/verify.py
timeout 120 cargo test --locked --offline -p intentower-cli --lib \
  gate::provenance::tests::sha256_matches_the_published_test_vectors -- --exact
timeout 120 cargo build --locked --offline -p intentower-cli --bin intentower
timeout 120 python3 -B tests/test_gate_isolation.py GateIsolationTests.test_po_edit_during_solving_is_stale
./target/debug/intentower baseline
```

摘要函数通过 4 个已知答案向量，覆盖空内容及多块输入。全域性质从实际返回字节的生产摘要与记录值的比较开始；本次没有证明摘要实现对任意字节符合密码学标准。清单建立、枚举完整性、两次读取之间已经撤销的变化、抗碰撞性以及报告交付仍在范围之外。此次没有生成新的 Event-B 模型 PO。

**独立技术复核。** 非作者 `recheck_review` 单独重跑第一条命令并以 `cmp` 与冻结记录比对，两条命令均退出 0。复核覆盖固定源码、库语义、逐项观察、5 条归纳及连接查询、S01–S13 和两处源码变异。另用独立预期检查了 149 个条目的清单，组合 13 种字节长度、全匹配或 29 个混合异常（含目录路径）以及其他来源的失效，8 组均通过。无需新增人类裁定。

```yaml
task_id: INPUT-RECHECK
status: done
changed_files:
  - tasks/TASK-INPUT-RECHECK.md
  - evidence/experiments/INPUT-RECHECK/probe.py
  - evidence/experiments/INPUT-RECHECK/probe.rs
  - evidence/experiments/INPUT-RECHECK/verify.py
  - evidence/experiments/INPUT-RECHECK/proof.json
commands_run: ["见实测与复现、独立技术复核；基线检查为 9 个哈希、5 项模型映射通过"]
acceptance: ["passed：同条目比较和两处任意长度归纳", "passed：空序列、已有信号、任意位置和组合异常", "passed：下游证明重放、变异见证和独立复核"]
proof_obligations: {status: applicable, total: 5, discharged: 5, not_discharged: 0, unknown: 0, unsupported: 0}
remaining_risks: ["正常返回条件下的源码归纳依赖已说明的人工连接、库语义及工具链；摘要标准符合性仅有有限测试"]
intent_or_spec_changed: false
next_task_suggestion: "分批提交 INT-006 / SPEC-006 文档及 INPUT-RECHECK 验证证据"
```
