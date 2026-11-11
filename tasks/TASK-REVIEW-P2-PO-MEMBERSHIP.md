# REVIEW-P2-PO-MEMBERSHIP — 检测验证期间 PO 文件集合漂移

- 用户授权 P2 第七项；Parent INT-003 I-01/I-02/I-03/I-05；SPEC-003 当前输入/清单完整性及 STALE 契约。
- Allowed edits：生产 gate/policy.rs；直接 T38 测试，本任务/results/独立审阅及序列综合检查记录。
- 验证完成时重新枚举本次独占 POG 目录 .bpo 集合，对比验证前钉住的集合；新增、移除、无法读取均显式漂移，将有效状态归一为 STALE，禁止 PASS。原始观测保留；新文件不得补作已检查 input。
- 仅本次目录的 .bpo 参与集合比较，不误报普通旁文件或其他运行目录；继续拒绝 FIFO 等非普通文件，不阻塞读。
- 验收：求解时新增 PO 在 unsat/sat 下均exit2/STALE，诊断点名；新FIFO明确拒绝；旁文件与其他目录新增PO不影响正常判定；既有内容漂移、重复PO及scope回归，独立复核。
- 完成七项后运行一次全套整合验证、检查protected字节及baseline，只记录结果不重钉、不提交。无Intent/Spec/模型修改或源码形式证明声明。
