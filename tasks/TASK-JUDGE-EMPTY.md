# JUDGE-EMPTY — 验证生产 judge 的空清单性质

父意图 [INT-004 I-01 至 I-03，工作顺序第 2 项](../docs/INT-004.md)，父规范 [SPEC-004 §4.1](../docs/SPEC-004.md)。在四项可信前提下，检查任意两个布尔标志、任意合法空 `Vec<Outcome>` 上生产函数返回的 `Decision.verdict` 不能为 `Pass`。对应 MODEL-008 M1 的 `@pass_nonempty` 和独立场景 S02、S10。

交付范围为本记录及 [JUDGE-EMPTY 实验目录](../evidence/experiments/JUDGE-EMPTY/)。在临时副本检查原版和仅删除非空条件的变异版。原版的反例查询须为 UNSAT；变异版须用同一契约检出违反，并在构建成功、清单完整、清单为空时实际返回 PASS。记录工具、命令、输入、结果、假设和独立复核。全域三值对应属于后续任务。

## 结果与复现

在仓库根目录执行 `python3 evidence/experiments/JUDGE-EMPTY/check.py`（退出 0）。脚本离线构建两个临时副本，各自在同一次 Rust 编译中生成供分析的 LLVM 位码和供回放的库。命令参数见[检查脚本](../evidence/experiments/JUDGE-EMPTY/check.py)，源文件哈希、工具版本、变异 diff、完整 SMT 查询及各次返回值见[运行结果](../evidence/experiments/JUDGE-EMPTY/result.json)。

| 对象 | 同一反例查询 | 真实调用回放（清单为空） |
|---|---|---|
| 原版 | 所有 LLVM 正常返回指令的唯一结果为常量 false，cvc5 给出 UNSAT | 四种标志组合均返回 INCOMPLETE |
| 临时移除非空检查 | 返回操作数为非常量，保守查询给出 SAT | 构建成功且清单完整时返回 PASS，另三组返回 INCOMPLETE |

[探针](../evidence/experiments/JUDGE-EMPTY/probe.rs)接收两个任意布尔标志和一个任意合法的 Rust 向量，仅在长度为零时调用真实 `judge` 并观测其 `Decision.verdict`。因此形式检查覆盖具有预留容量的空向量。[回放](../evidence/experiments/JUDGE-EMPTY/replay.rs)则使用具体的 `Vec::new()`，同时核对直接返回值与探针结果。两个临时构建均给原函数加相同的内联提示，保持生产函数体与返回路径可供编译器联合分析。

**证明边界。** 检查器通过编译器配套的 LLVM C API 枚举探针的全部正常返回指令，对非常量布尔返回值允许真和假，保守地包含不可达返回点。故 UNSAT 足以排除域内正常返回 PASS；变异版的 SAT 仅表示可能违反，实际回放使其成为具体反例。本结果依赖记录版本的 rustc、LLVM 优化保留 Rust 程序语义、标准库、位码读取及 cvc5 的正确性；没有用手写库函数摘要替换生产操作。结论限于返回的判定值，终止性、资源耗尽和非空输入仍在本检查之外。此处记录 1 项源码性质，变异复用同一性质；MODEL-008 的 Event-B PO 数量另计。

**独立复核通过。** 非作者 `review_empty_verification` 审查了探针、返回指令的枚举和抽象、真实调用回放，核对了 10 个输入哈希、两版编译输入及 8 行回放记录，并对冻结的查询独立运行 cvc5，复得 UNSAT / SAT。复核使用同一轮构建的证据，未另行重编译。未发现需回到 INT 裁定的选择。
