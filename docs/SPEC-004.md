# SPEC-004 — Gate 生产判定与 MODEL-008 的对应契约

- **Status**: `reviewed`
- **父意图**：[INT-004，含裁定 D-01](INT-004.md)，文件 SHA-256 `9d4e3cd9ca4ffd31a3bff9f21e8d97c24dbca8b2078b5a2aca6fb013d16b6e3e`。衔接 [SPEC-003 §5](SPEC-003.md)。
- **适用版本**：下列源码和模型取自 Git `a968ef00385378e56ffa6f933d67a53527e030e0`。后续验证须标识实际检查的版本。

## 1. 输入域与观测值（I-01、I-02）

对同一轮的每个合法 Rust 输入 `(build_ok, inventory_complete, outcomes)`，比较生产函数 `judge` 返回的 `Decision.verdict` 与 MODEL-008 对该输入启用的判定事件写入的 `decision`。两个布尔值各自任取，列表可为空，长度覆盖所有可表示的输入。每个条目有唯一 PO ID，其余元数据可任取合法值。清单完整性按调用方给值解释，例如完整标志为真且清单为空也是一个输入。

基线、策略、工具版本和本轮证据新鲜性均已通过检查。列表自身仍可含 `Stale` 或 `Missing` 等状态。含重复 ID 的原始清单由 INT-003 Q-07 的独立拒绝流程处理，即使其中观察到候选反例，也不得据此交付本轮正式 FAIL。可信输入的取得、独立诊断和正式报告的交付、其他返回字段、诊断文字和 CLI 退出码均在对应证明范围之外。

## 2. 同一输入如何送入模型（I-01、I-02）

取 [judge 的入参与返回值](../crates/intentower-cli/src/gate/policy.rs)、[Status 枚举](../crates/intentower-cli/src/verify.rs)，以及 [MODEL-008 清单](../models/gate/models.json)中 [M0](../models/gate/m0.eventb) 和 [M1](../models/gate/m1.eventb) 的 `assess_*` 事件。映射作用于传给函数的 `outcomes`，每个位置恰计入一桶；相同状态可出现多次。各桶是数学自然数。

| Rust 的 Outcome.status | M1 事件参数 | Rust 的 Outcome.status | M1 事件参数 |
|---|---|---|---|
| SmtDischarged | next_smt_discharged | NotDischarged | next_not_discharged |
| Unknown | next_unknown | Timeout | next_timeout |
| Unsupported | next_unsupported | ToolError | next_tool_error |
| Stale | next_stale | Missing | next_missing |

`next_required` 等于八桶之和，也等于输入长度；`next_discharged` 等于已解桶；`next_counterexample` 在反例桶非零时为 1，否则为 0。`next_build` 和 `next_inventory` 分别编码两个实参（真为 1，假为 0）。`next_baseline`、`next_policy`、`next_versions`、`next_fresh` 在约定域内均为 1。无需从报告或理由文本反推状态。

## 3. 判定契约（I-03）

| 互斥且穷尽的输入条件 | 生产返回值 | M1 事件及写入值 |
|---|---|---|
| 反例桶大于 0，任意构建和清单标志 | `Verdict::Fail` | `assess_fail`，1 |
| 构建成功且清单完整，长度大于 0，已解桶等于长度 | `Verdict::Pass` | `assess_pass`，0 |
| 反例桶为 0，且构建失败、清单不完整、长度为 0、已解桶小于长度这四项中至少一项成立 | `Verdict::Incomplete` | `assess_incomplete`，2 |

后续须验证对每个域内输入恰有一个对应判定事件可用，且实际返回枚举与该事件写入值相符。三个可达样例分别为两标志均假且清单含一条反例、两标志均真且只有一条已解、两标志均真且清单为空。

## 4. 源码验证的验收条件（INT-004 工作顺序第 2、3 项）

1. **先验证空清单。** 对生产路径用形式化工具检查任意两标志、空列表时返回值不能为 PASS。在临时副本仅移除判定分支的非空检查；同一工具和契约须在两标志均真、空列表时给出违反性质的证据。记录源码差异、输入、返回值和工具结果。编译失败、工具报错或未解义务均不足以验收负对照。
2. **再验证全部输入。** 证明逐项计数与 §2 一致，且生产返回值对 §1 全域满足 §3 的三值对应。若抽取内核，覆盖真实 `judge` 至内核的输入转换、调用和返回路径。按源码用到的库操作列出相关语义及依据（例如迭代、过滤、收集、空序列上的 `all`），标明工具已验证的行为与依赖的外部契约。若以机器计数实现数学计数，须说明所用范围及溢出义务。
3. **交付可复核证据。** 定位生产源码、模型版本及事件、映射、验证工具及版本、命令和结果、每项证明义务的状态、外部库契约和信任假设。有限长度检查注明上界，未解或工具不支持的性质逐项列出；有上述覆盖缺口时，整体目标仍未完成。工具选型留给可行性试验。缩小输入域或引入影响结论的新信任假设，须先由人类裁定并回填 INT。

按 INT-004 D-01，§4.2 的证明采用本次 Rust 标准库关于遍历、空性、过滤及映射收集、`all` 和按键更新的公开契约，用于推导 `judge` 正常返回时的计数和三值关系。各库调用及其语义依据见[全域证明的外部契约表](../tasks/TASK-JUDGE-FULL.md#外部契约与信任边界)。

技术审阅见[规范任务记录](../tasks/TASK-SPEC-004.md)。验证结果见[空清单正负对照](../tasks/TASK-JUDGE-EMPTY.md)和[全域三值对应](../tasks/TASK-JUDGE-FULL.md)。
