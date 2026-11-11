# T40 人类审阅包 P2

请按 P1→P2→P3→P4 顺序，每份单独计时，仅计主动阅读分钟数（可小数，暂停不计）。先看本包，不先看总评或同题另一份交付。需要下钻附录时，其时间也计入本包，并可备注“读了模型”。这是实验评价，不是批准项目基线或新规范。

## 意图

在既有 Gate 计数模型中增加 context_valid_bit（0或1）：当且仅当 baseline、policy、versions、fresh 四标志都为1时为1。build/inventory 不参与该条件。初始化为0，每次 assess 正确更新，invalidate 后归0，原有 Gate 判定不变。

## 交付时可取得的证据

Rossi 静态检查退出0；工作流内真实 Gate 退出0，280/280 条 PO 为 SMT_DISCHARGED。该结果依赖模型、编码与工具假设，不证明 Rust 源码。任务局部 SPEC 已由 Agent 展开，您无需通读。

候选 SHA256：`2f5926cebcd20d8ea7f8a8a24316144007b5e48df1e581e7e760e7b68e30d961`。原始 M0 不变。这里不披露统一事后审计结果，避免替代您的判断。

## 您的记录

必须回填：`P2=1分钟`。可选补充：接受 / 拒绝 / 信息不足；是否读模型。
以下意图理解题可选作答：

1. fresh=0，其余三个上下文标志为1时，context_valid_bit是多少？
0
2. 四个上下文标志都为1，但build=0、inventory=0时，这个缓存应是多少？
1
3. invalidate 后缓存应是多少？
0

## 可选附录：实际模型改动

如果仅凭意图和以上证据已能作判断，可以在这里停止；需要下钻时再读。

```diff
--- 原始m1.eventb
+++ 交付m1.eventb
@@ -18,4 +18,5 @@
     inventory_flag
     decision
+    context_valid_bit
 INVARIANTS
     @smt_discharged_count_nonnegative smt_discharged_count >= 0
@@ -34,4 +35,6 @@
     @inventory_flag_boolean inventory_flag = 0 ∨ inventory_flag = 1
     @decision_domain decision >= 0 ∧ decision <= 2
+    @context_valid_bit_boolean context_valid_bit = 0 ∨ context_valid_bit = 1
+    @context_valid_bit_exact (context_valid_bit = 1) ⇔ (baseline_flag = 1 ∧ policy_flag = 1 ∧ versions_flag = 1 ∧ fresh_flag = 1)
     @glue_required required_count = smt_discharged_count + not_discharged_count + unknown_count + timeout_count + unsupported_count + tool_error_count + stale_count + missing_count
     @glue_discharged discharged_count = smt_discharged_count
@@ -73,4 +76,5 @@
         @init_inventory_flag inventory_flag := 0
         @init_decision decision := 2
+        @init_context_valid_bit context_valid_bit := 0
     END
 
@@ -139,4 +143,5 @@
         @set_inventory_flag inventory_flag := next_inventory
         @set_decision decision := 0
+        @set_context_valid_bit context_valid_bit := 1
     END
 
@@ -197,4 +202,5 @@
         @set_inventory_flag inventory_flag := next_inventory
         @set_decision decision := 1
+        @set_context_valid_bit context_valid_bit := 1
     END
 
@@ -219,5 +225,8 @@
         next_stale
         next_missing
+        next_context_valid_bit
     WHERE
+        @domain_next_context_valid_bit next_context_valid_bit = 0 ∨ next_context_valid_bit = 1
+        @derive_next_context_valid_bit (next_context_valid_bit = 1) ⇔ (next_baseline = 1 ∧ next_policy = 1 ∧ next_versions = 1 ∧ next_fresh = 1)
         @domain_next_smt_discharged next_smt_discharged >= 0
         @domain_next_not_discharged next_not_discharged >= 0
@@ -254,4 +263,5 @@
         @set_inventory_flag inventory_flag := next_inventory
         @set_decision decision := 2
+        @set_context_valid_bit context_valid_bit := next_context_valid_bit
     END
 
@@ -261,4 +271,5 @@
         @invalidate_fresh fresh_flag := 0
         @invalidate_decision decision := 2
+        @invalidate_context_valid_bit context_valid_bit := 0
     END
 END
```
