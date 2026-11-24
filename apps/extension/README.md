# 星际学伴 · 网页投递扩展

## 装载
1. `chrome://extensions` → 开发者模式 → 加载已解压 → 选本目录。
2. 扩展 ID 应为 `kkehkpdlfdjmcihdcmneohiphhgpckhl`。

## 配置通道（一次性）
1. 宿主侧启动 `sc-ingest`，取得随机端口与一次性令牌。
2. 弹窗填入端口（1024–65535）与令牌，点「保存通道」。
3. 令牌只存 `chrome.storage.session`，投递启动即删除。

## 冒烟
1. 打开任意 `http(s)` 文章页，点「收录当前页」。
2. 成功显示「已收录，共 N 字节」；失败只显示 `N-xx`，不自动重试。

## 边界
- 只投递到 `http://127.0.0.1:<port>/ingest`。
- 不读 Cookie、不写业务数据、不调用模型。
- 令牌失效请在弹窗重新保存。

## 卸载
在 `chrome://extensions` 移除即可。