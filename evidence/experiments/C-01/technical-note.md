# C-01 准备证据（非参与者阅读材料）

任务起点 `8a0e723`；这是新研究刺激，使用局部标识 MODEL-901/902，非正式产品模型编号或人工批准。真实命令、开始时间、墙钟、退出码和标准输出/错误见 commands.json。使用当前源码离线构建的 intentower 0.1.0、Rossi 0.2.3、cvc5 1.4.2 [git 282d5e0 on branch HEAD]；外层120秒、各工具调用10秒超时。

## 追溯

| 案例条款 | 模型对应 | 检查与限度 |
|---|---|---|
| I1 | held/paid整数；三个不变量、INITIALISATION | 初始化 INV 义务；类型来自 Rossi 类型化模型，非文本猜测 |
| I2 | reserve，space 守卫及 take 动作 | 相关 INV；未修改 paid 的行为也核对源码 frame，不伪称额外PO |
| I3 | pay 的 has_hold 守卫、两个同时赋值 | INV；没有加总量<5的额外限制，满额仍可转换 |
| I4 | cancel_hold；不包含取消付款事件 | 相关 INV + 模型文本核对 |
| I5 | 仅两个计数及原子步骤 | 无实现、身份、时间、并发或真实支付语义；不得从INV推导活性/响应时间 |
| I6 | 参与者包中的流程规则 | 来自 INT-001 §3；不是 Event-B 所证明的审批机制 |

正例：10/10 SMT_DISCHARGED，verify退出0。负例仅将 reserve 的 `held + paid < 5` 改为 `<= 5`：9条SMT_DISCHARGED、1条NOT_DISCHARGED，退出1；容量边界错误被实际求解发现。报告依然含 ASSUMPTION_CONSISTENCY_NOT_ESTABLISHED。未调用本案例正式 gate；verify报告的gate.status字段不能冒充完整Gate基线/版本验收。仓库baseline只读检查正常与此模型批准无关。

## 归档和重现

`runs/positive` 与 `runs/negative` 是本次临时工作区的原样副本，含各自输入、报告和POG产物；原报告仍引用 commands.json.workspace 下的绝对路径，未重写工具证据。对应归档文件为 `runs/<原工作区相对路径>`，freeze.json 将记录全部字节哈希。`model/`是研究正例源，负例源也已保留。

有当前精确版本工具时可对归档 model 重新运行 `intentower verify <model目录> --model-id MODEL-901 --timeout-secs 10 --out <新的输出目录>`（负例MODEL-902），外层加120秒超时。不要覆盖此次证据。重新生成时间/路径可以不同，预期义务和状态不变。

## 研究限制

题目测试可回看材料的理解，不测闭卷记忆。受试者有本项目经验，且工作区/工具日志可访问，曝光只能依本人声明，不能宣称安全盲法。单人单例、Agent编制案例、不涉及真实用户需求签署，没有对照或随机化；即使全对也不证明普遍效果、工作流因果优势或完整 G-01 成本达标。

首次响应尚未发生。独立审查应核对题目无歧义、标准答案与包一致、评分不追认改动、原始模型结果支持摘要以及上述边界；审查后将相关文件冻结，再交付参与者。
