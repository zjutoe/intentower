# TASK-T40 — 两种工作流的配对微型变更实验

- **Parent**: 阶段计划 P5/T40、RQ-03/RQ-05；批准 INT-003 I-02/I-03/I-04/I-07/I-08，SPEC-003 §5/§8。起点为 T39 提交 `0175393`，工作区干净。用户已指派启动 T40，并同意逐份计时审阅四份交付、回填分钟数。
- **Result**: `docs/evaluation.md` 与 `evidence/experiments/P5-T40-*` 的协议、实际四次交付、原始日志/模型、测量和审查包；`tasks/T40-results.json` 交接。零生产修改；不提交、不启动 T41。
- **Design**: 两个配对变更，每个分别执行普通工作流 O 与 Intentower 工作流 I（共4次）。每次从已钉 M0/M1 的相同字节独立开始；只改隔离副本的 `m1.eventb`。两项都是既有 Gate 语义的派生状态表示，不能修改既有判定、状态、事件或批准意图。
- **Case A**: 增加 `undecided_count`，始终等于 UNKNOWN/TIMEOUT/UNSUPPORTED/TOOL_ERROR/STALE/MISSING 六类原始计数之和，明确不含 NOT_DISCHARGED。初始化、三个 assess 事件及 invalidate 后保持关系；原始计数不因缓存而被改写。
- **Case B**: 增加 0/1 变量 `context_valid_bit`，当且仅当 baseline/policy/versions/fresh 四标志全1时等于1；build/inventory 不参与它。初始化0、三个 assess 更新正确、invalidate 后归0；不改变判定规则。
- **Common inputs**: 本任务/实验规则、各自 brief、相同 M0/M1 起点；两者均可 Rossi 静态检查。按同一原生 Codex 渠道、新隔离上下文、无指定模型覆盖执行。无法核实服务型号则记录 unknown，不冒称 Pi/Strata 或弱模型成绩。
- **Treatment**: O 采用任务描述→模型编辑→静态检查/自审→交付；I 额外推导 task-local Spec/追溯，并在交付前运行当前 Gate。O 不在交付前获得 formal Gate 反馈；这明确定义了一个“普通 Event-B 编辑+静态检查”基线，不代表所有普通 Agent 或 Rust 开发工作流。
- **Limits**: 每次最多3次检查/2次失败后修正；所有尝试保留。任务相关输入之外不读仓库历史、旧完成模型、其它参与者输出或协议外参考答案。属于约定的闭卷修改条件；共享文件系统不是安全隔离，不声称拥有独立访问遥测。
- **Instrumentation**: 固定控制脚本记录每次检查前模型字节、实际命令/退出码/stdout/stderr、单调时钟耗时及总时间；Gate 报告记录实际 PO/状态。时间起点为调度、终点为控制器 finish，含排队/工具等待，不等于模型推理时间。原生 token/工具调用总量未暴露则不猜。
- **Independent oracle**: 四份交付全部冻结后，统一进行形式化审计/前提检查和非作者语义审查，不将隐藏审计反馈回普通参与者。形式化审计时间与工作流内 PO 时间分列；失败PO条数不等于缺陷数，缺陷按审阅确认的独立根因统计，未证实不填0。
- **Human metric**: 四份编号包提供同一任务意图和可核实交付信息，普通包含diff/静态结果，I包含意图/验证摘要并可下钻。用户逐份计时；主动阅读分钟数只能来自本人回填。缺失为 null/not_run，不用聊天等待时间代替。不要从4次观察推导显著性、普适能力或因果效果。
- **Preparation/review**: 实验协议与控制脚本先由非作者作研究有效性复核，再启动参与者；允许独立隔离夹具校准，但不混入4次样本。结果冻结后复用该非作者核对来源/根因/范围，不为记结论另开审阅者。
- **Allowed edits**: 本任务、`tasks/T40-results.json`、`docs/evaluation.md`、`evidence/experiments/P5-T40-*`；执行与候选只在独占 `/tmp/intentower-t40-*`。真实 INT/SPEC、模型、策略、baseline、旧证据、AGENTS 和阶段计划不变。
- **Acceptance**: 两种工作流各2次实际微型变更与全部尝试可复核；实际人类分钟数/缺陷根因数/修复轮次/工作流内和审计 PO 时间分别记录；独立复核实质发现解决或列为未完成；小样本限制、工具信任和模型/源码边界明确；保护输入保持。若缺人类回填或某次未完成，如实 needs_review，不宣称全部验收通过。
