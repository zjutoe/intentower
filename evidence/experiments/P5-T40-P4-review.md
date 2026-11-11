# T40 人类审阅包 P4

请按 P1→P2→P3→P4 顺序，每份单独计时，仅计主动阅读分钟数（可小数，暂停不计）。先看本包，不先看总评或同题另一份交付。需要下钻附录时，其时间也计入本包，并可备注“读了模型”。这是实验评价，不是批准项目基线或新规范。

## 意图

在既有 Gate 计数模型中增加 undecided_count，缓存 UNKNOWN、TIMEOUT、UNSUPPORTED、TOOL_ERROR、STALE、MISSING 六类原始计数之和；不含 NOT_DISCHARGED。初始化和每次 assess 后保持关系。invalidate 保留原始计数，因此缓存仍对应这些原始计数。原有判定、守卫与状态不变。

## 交付时可取得的证据

Rossi 静态检查退出0；工作流内真实 Gate 退出0，278/278 条 PO 为 SMT_DISCHARGED。该结果依赖模型、编码与工具假设，不证明 Rust 源码。任务局部 SPEC 已由 Agent 展开，您无需通读。

候选 SHA256：`238924fac7f18647933e829829d8e02c261e9fab73296d2be3e69e4fa5aab1ad`。原始 M0 不变。这里不披露统一事后审计结果，避免替代您的判断。

## 您的记录

必须回填：`P4=0.6分钟`。可选补充：接受 / 拒绝 / 信息不足；是否读模型。
以下意图理解题可选作答：

1. 缓存应不应该包含 NOT_DISCHARGED？
不含
2. UNKNOWN=2、TIMEOUT=1、NOT_DISCHARGED=4，其余未决计数为0时，缓存是多少？
3
3. invalidate 后原始六类计数未变，缓存应保留原和还是按交付报告重算？
保留

## 可选附录：实际模型改动

如果仅凭意图和以上证据已能作判断，可以在这里停止；需要下钻时再读。

```diff
--- 原始m1.eventb
+++ 交付m1.eventb
@@ -11,4 +11,5 @@
     stale_count
     missing_count
+    undecided_count
     baseline_flag
     policy_flag
@@ -27,4 +28,6 @@
     @stale_count_nonnegative stale_count >= 0
     @missing_count_nonnegative missing_count >= 0
+    @undecided_count_nonnegative undecided_count >= 0
+    @undecided_count_exact undecided_count = unknown_count + timeout_count + unsupported_count + tool_error_count + stale_count + missing_count
     @baseline_flag_boolean baseline_flag = 0 ∨ baseline_flag = 1
     @policy_flag_boolean policy_flag = 0 ∨ policy_flag = 1
@@ -66,4 +69,5 @@
         @init_stale_count stale_count := 0
         @init_missing_count missing_count := 0
+        @init_undecided_count undecided_count := 0
         @init_baseline_flag baseline_flag := 0
         @init_policy_flag policy_flag := 0
@@ -132,4 +136,5 @@
         @set_stale_count stale_count := next_stale
         @set_missing_count missing_count := next_missing
+        @set_undecided_count undecided_count := next_unknown + next_timeout + next_unsupported + next_tool_error + next_stale + next_missing
         @set_baseline_flag baseline_flag := next_baseline
         @set_policy_flag policy_flag := next_policy
@@ -190,4 +195,5 @@
         @set_stale_count stale_count := next_stale
         @set_missing_count missing_count := next_missing
+        @set_undecided_count undecided_count := next_unknown + next_timeout + next_unsupported + next_tool_error + next_stale + next_missing
         @set_baseline_flag baseline_flag := next_baseline
         @set_policy_flag policy_flag := next_policy
@@ -247,4 +253,5 @@
         @set_stale_count stale_count := next_stale
         @set_missing_count missing_count := next_missing
+        @set_undecided_count undecided_count := next_unknown + next_timeout + next_unsupported + next_tool_error + next_stale + next_missing
         @set_baseline_flag baseline_flag := next_baseline
         @set_policy_flag policy_flag := next_policy
```
