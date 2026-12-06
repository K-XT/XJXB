# 星际学伴依赖契约

> 当前版本：v0.3.0  
> 本文件是 `scripts/verify_deps.py` 的唯一允许依赖矩阵来源。

## 约束

1. `sc-core` 不依赖任何 workspace crate。
2. `sc-agent` 不依赖 `sc-store`，只能通过工具层访问存储。
3. workspace 内依赖必须落在下表；新增或删除依赖边必须先修改本表。
4. 外部依赖新增必须先登记 `scripts/scverify/contracts.py` 并说明许可证与用途。

| crate | 允许依赖的 workspace crate |
| --- | --- |
| `sc-core` | 无 |
| `sc-parser` | `sc-core` |
| `sc-index` | `sc-core` |
| `sc-gateway` | `sc-core` |
| `sc-store` | `sc-core`, `sc-gateway` |
| `sc-tools` | `sc-core`, `sc-parser`, `sc-index`, `sc-store`, `sc-gateway` |
| `sc-agent` | `sc-core`, `sc-tools` |
| `sc-ingest` | `sc-core` |
| `sc-cli` | `sc-core`, `sc-parser`, `sc-index`, `sc-gateway`, `sc-store`, `sc-tools`, `sc-agent`, `sc-ingest` |
| `sc-desktop` | `sc-core`, `sc-index`, `sc-ingest`, `sc-parser`, `sc-store`, `sc-tools`, `sc-agent` |
| `workbuddy-broker` | 无 |
