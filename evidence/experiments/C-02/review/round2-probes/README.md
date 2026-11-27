# C-02 第二轮预审的六项合成故障检查

[历史复审记录](../preparation-round2.json) 的 `probe_script` 和 `raw_results` 分别归档为 [original.py](original.py) 和 [original-results.json](original-results.json)。原件中的绝对路径指向当时的工作目录。

| 原件 | SHA-256 |
|---|---|
| original.py | 54b33297bd3787e33b2aabe8cb76a2c1ab9ebf4e5ff3a460b4bd0788ba160624 |
| original-results.json | 3428de41167cc6395b1b1c1a457f1c955ecf34a483ed2a7deb2ee6fd9772bdb3 |

从要核验的仓库根目录运行以下命令。补丁仅将检出路径改为当前目录，并取消写入历史临时目录索引。六项断言和故障注入保持原样。新的临时工作目录由脚本输出，其中的 `results.json` 属于本次重放。

```sh
(
  set -e
  archive=evidence/experiments/C-02/review/round2-probes
  replay=$(mktemp -d)/replay.py
  patch -o "$replay" "$archive/original.py" < "$archive/portable.patch"
  python3 "$replay"
)
```

这六项检查覆盖工具丢失、主机信息读取失败、协议变化、冻结清单丢失、归档失败和混合分母统计。原始 105 次模型观测保存在 C-02 的 runs 目录。
