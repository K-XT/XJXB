# RT-12 replay fixture

只读冻结，T-21 `ctx_rt12_*` 用例消费。

| 文件 | 体积 | 口径 |
| --- | --- | --- |
| `system-rt12.txt` | 20,000 B | 精确；含中文与 emoji，压缩不裁 |
| `brief-rt12.txt` | 45,000 B | 精确；压缩后 25,600 B |
| `context-80k.txt` | 300,000 B | 12 段观察正文池（中文 + JSON 块 + ASCII 填充） |
| `retrieval-rt12.txt` | 145,391 B | 50 行 `node_id\trelevance\ttext`，relevance 递减 |
| `trace-rt12.txt` | 465 B | 12 行 `step <seq> <round> <tool> <status> <code> slice=<start>..<len>` |

校验：`ctx_rt12_fixture_shape`（体积、50 行、12 步）；精确字节：`ctx_rt12_bytes`（485,000 → 314,400）。