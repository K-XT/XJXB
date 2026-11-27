# sc-cli

无头调试与回归入口。

```powershell
# 解析正文并打印 Markdown 化结果
cargo run -p sc-cli -- parse fixtures/web/tech_blog.html

# 输出到文件
cargo run -p sc-cli -- parse fixtures/web/tech_blog.html --out target/parsed.md

# 查看候选知识点与规则信号
cargo run -p sc-cli -- extract fixtures/web/tech_blog.html --trace

# 验证流式聚合、Mock Gateway、错误映射与重试策略
cargo run -p sc-cli -- gateway-check
```

`plan`/`replay` 仍依赖真实 Bridge 会话和冻结运行轨迹，本轮未伪造。
