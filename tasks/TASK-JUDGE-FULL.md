# JUDGE-FULL — 生产 judge 与 MODEL-008 的三值对应

本任务执行 [INT-004 工作顺序第 3 项](../docs/INT-004.md)和 [SPEC-004 §2–4](../docs/SPEC-004.md)。前置的[空清单检查](TASK-JUDGE-EMPTY.md)已完成。验收对象是约定输入域内正常返回的 `Decision.verdict` 及每个输入位置到状态桶的映射。

允许编辑本任务记录、[本次实验证据](../evidence/experiments/JUDGE-FULL/)和读取模型的专用检查示例。验收须定位生产分支、列表归纳、机器计数范围、MODEL-008 三个事件的守卫与赋值、各项工具结果及外部库契约。分别记录实测、机器解出的义务、人工核对的连接及待裁定的前提。

## 结果与证明链

在四个上下文标志均有效、输入来自同一轮的前提下，以下两组查询以同一 SPEC 关系为中介：有有效反例时为 1；否则，构建成功、清单完整且非空、已解数等于总数时为 0；其余为 2。两端分别使用 Rust 枚举和 Event-B 事件的真实赋值。只比较正常返回的判定值。重复 ID 依 INT-003 Q-07 另行处理。

| 检查 | 实际结果 | 覆盖 |
|---|---|---|
| 源码侧前缀归纳 | 9 项 UNSAT | 初始空前缀 1 项，追加每种状态各 1 项。保持逐位置的八桶计数、候选反例个数和全已解谓词，同时检查递增不会超过 `usize::MAX` |
| 源码侧三值判定 | 1 项 UNSAT | 生产分支的五个布尔观测共有 32 种取值。最终归纳不变量下，每个可达组合均返回 SPEC 要求的 Rust 枚举 |
| MODEL-008 的三个判定事件 | 7 项 UNSAT | 对任意八个非负计数及两个布尔标志，三个真实守卫恰一成立，各自与 SPEC 条件等价，启用事件写入正确的 `decision` |
| 检查条件可满足及灵敏度 | 5 项 SAT | 三种模型判定各自可达；归纳的最后一次机器计数递增可达（算术域）；故意漏记首条 Missing 可使不变量失败 |

**生产源码的连接。** 对固定版本的 [judge](../crates/intentower-cli/src/gate/policy.rs)，检查器按整文件哈希取出计数循环、反例筛选、全已解谓词及最后的判定表达式，原样送入 rustc。八种单条输入实际产生的键、匹配位与已解位进入归纳；另用真正的 `judge` 交叉核对其返回。32 个组合穷尽最后表达式读取的五个布尔量，包括在真实列表上无法同时成立的组合。对固定源码人工核对了从实参到这些语句、从局部绑定到 `Decision { verdict, counts, .. }` 的路径。其余语句构造诊断和副本，正常返回时不修改这两项绑定。没有抽取或替换生产内核。[源码投影](../evidence/experiments/JUDGE-FULL/rust_projection.py)

**归纳的含义。** 对长度为 `n` 的前缀，用按位置定义的八个数学计数作参考。实际键缺失按 0 解释。归纳不变量要求每桶等于参考计数、八桶和为 `n`、筛出的反例数等于反例桶、全已解当且仅当已解桶等于 `n`。一步追加只递增该状态的桶，匹配则增加反例数，全已解位与新条目的判定取合取。`all` 允许提前返回假；后续元素不改变已有的假值。每次读取下一个位置时 `n < length <= usize::MAX`，因此数学递增与 Rust 的机器加法相符。P0 空前缀加上八个保持步骤覆盖所有可表示的有限长度。这里的前缀转移是按下列库契约对源码给出的演绎步骤，工具检查的是它们的初始、保持和最终条件。[归纳查询与结果](../evidence/experiments/JUDGE-FULL/source.json)

**模型的连接。** 从项目清单定位 M0、M1，Rossi 读取 M1 三个 `assess_*` 事件的守卫和赋值，检查器使用现有的类型化 F0 编码器。八个计数是任意非负整数，派生量为总数、已解数和反例存在标志；四项上下文标志为 1，构建和清单标志独立。模型侧 7 项义务是本次对应检查，既有的 270 条模型 PO 另计。临时把 `assess_fail` 的写入值从 1 改为 0，检查器退出 1，`fail-decision` 返回 SAT。[模型检查程序](../crates/intentower-cli/examples/judge_full_model.rs) · [模型查询与结果](../evidence/experiments/JUDGE-FULL/model.json)

## 外部契约与信任边界

下表列出从实际库调用到归纳转移所需的语义。依据是本次 `rustc --print sysroot` 下随工具链交付的 `share/doc/rust/html/` 文档。涉及字符串值时，桶的键按字符串内容比较；ID 的内容和长度不会改变一个匹配条目产生一个元素的事实。

| 生产操作 | 需要的契约（均指正常返回） | 本地 rustdoc 定位 |
|---|---|---|
| `for outcome in &outcomes`、`iter`、`len/is_empty` | 一次遍历按位置覆盖每个元素；空性等价于长度为零；向量的预留容量不参与判定 | `std/vec/struct.Vec.html`、`std/primitive.slice.html#method.iter` |
| `filter(...).map(id.clone()).collect::<Vec<_>>()` | 谓词为真的每个位置产生一个元素；复制空字符串也保留该位置。因此结果非空等价于存在匹配 | `std/iter/trait.Iterator.html` 的 `filter`、`map` 和 `collect` |
| `all(...)` | 空序列为真；一旦某项为假，整体为假 | `std/iter/trait.Iterator.html#method.all` |
| `BTreeMap::new/entry(key).or_insert(0)` | 初始为空；返回指定键的值或初始化为 0，更新该值保留其他键。桶值经受检的 `usize` 范围内递增 | `std/collections/struct.BTreeMap.html#method.entry`、`std/collections/btree_map/enum.Entry.html#method.or_insert` |

用户已裁定“接受公开契约”，见 [INT-004 D-01](../docs/INT-004.md)。上表列出的库语义是本项证明的信任前提。结论还依赖记录版本的 Rust 编译器、Rossi 类型化、项目的 F0 编码器及 cvc5。本次核验覆盖正常返回的判定值。标准库实现本身、内存分配成功、函数终止和工具正确性在证明范围之外。

## 复现

在仓库根目录，版本 `a968ef00385378e56ffa6f933d67a53527e030e0`，使用 x86_64-unknown-linux-gnu、rustc/cargo 1.99.1、Rossi 0.2.3、cvc5 1.4.2 和 Python 3.13.9。查询执行时的 INT 文件 SHA-256 为 `feeef184b16dccdd44bb32a83331ab7a60c37943b31ed7584102b3ec8419d098`，SPEC 为 `0b4f730d20e687749fe1af3181722a6ebd57045e89afdd9866f2a1dfa1e75e81`。随后回填的 D-01 接受了该轮查询使用的库契约。源码和模型文件哈希见两份结果文件。

```sh
python3 -B evidence/experiments/JUDGE-FULL/induction.py
timeout 30 rossi validate models/gate/m0.eventb models/gate/m1.eventb --quiet
timeout 120 cargo run --locked --offline -p intentower-cli --example judge_full_model
```

三条命令均退出 0。第一和第三条的标准输出分别对应 `source.json` 与 `model.json`。

## 独立复核与交接

非作者 `judge_full_review` 重新构建并运行源码和模型检查，结果与两份冻结 JSON 逐字节相同。复核者另将 32 行实际 Rust 分支表直接与 M1 守卫及赋值放入同一查询，寻找不同判定得到 UNSAT；空清单、仅已解、反例与未决共存、已解与缺失共存、构建失败五个指定输入的预期判定均可满足。复核确认返回字段和人工推导的递推关系与固定源码吻合。上述额外核查单列，不计入 17 项义务。

- `status: done`。在 D-01 接受的契约下，约定输入域内每条 PO 恰计一次，`judge` 正常返回的三值与 MODEL-008 一致。17 项反例查询均为 UNSAT，5 项正式对照均为 SAT。
- `intent_or_spec_changed: true`。本次收尾在 INT-004 回填 D-01，并同步 SPEC-004 的父版本与证明前提。

<details>
<summary>D-01 裁定请求的文本长度记录</summary>

选择题及选项（required_text_chars = 189，摘录 UTF-8 SHA-256 为 `2f2329701f9f90a301ebd75403ee3fc613de81947aab7142bc9bf5835ac2f3da`，不含末尾换行）：

```text
INT-004 要求由你裁定新增的信任假设。对于全输入域证明，是否允许采用本次 Rust 版本的标准库公开契约（例如迭代按位置访问、filter/map/collect 保留匹配项、all 的空序列语义、BTreeMap 按键更新），并将库实现满足这些契约列为信任前提？两种选择都保留全部输入和三值语义。
允许采用标准库契约，结论中列出该前提（建议）
要求机器验证这些库行为，当前保留为未证义务
```

交接中再次呈现的裁定说明（required_text_chars = 192，摘录 UTF-8 SHA-256 为 `ec06ea52a1cd6880b9d4f6fbf73f6c7e359b1c2f60bfb60eaab6255620765f0a`，不含末尾换行）：

```text
**还需你裁定一个前提：是否接受 Rust 标准库的公开契约作为本项证明的信任前提？** 具体涉及迭代逐位置访问、过滤收集保留匹配项、`all` 的语义，以及 `BTreeMap` 按键更新。本次已核对生产源码如何使用这些操作，尚未机器证明标准库内部实现。

我建议**接受这些公开契约**，并在 INT-004 中明确结论适用于函数正常返回时。若要求连标准库实现也做机器验证，任务将保留相应的未证义务。
```

</details>
