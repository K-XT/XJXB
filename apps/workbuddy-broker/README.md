# WorkBuddy OAuth Broker

这个服务只负责 WorkBuddy OAuth 换票、Token 刷新和 Open API 转发。桌面端不保存
`client_secret`、access token 或 refresh token，也不把知识正文写入 Broker。

当没有开放平台应用凭据时，Broker 自动切换到 WorkBuddy 插件登录协议：向
`www.codebuddy.cn/v2/plugin/auth/state` 申请登录 state，手机扫码完成后由 Broker
轮询换取账号 Token。这条回退路线不需要开放平台应用审核，但不能保证云端任务 API
或兑换码能力可用。

## 当前支持

- `GET /oauth/start`：生成 WorkBuddy 授权地址。
- `GET /oauth/qr/start`：手机扫码后进入 WorkBuddy 授权页。
- `GET /oauth/callback`：换取 Token 并回调桌面端的短期会话。
- `POST /api/qr/start`：创建十分钟有效的扫码登录请求。
- `GET /api/qr/status/{login_id}`：桌面端使用轮询令牌领取扫码结果。
- `GET /api/profile`：读取当前用户昵称和头像。
- `GET /api/tasks`、`POST /api/tasks`、`GET /api/tasks/{task_id}`：查询和创建云端任务。
- `POST /api/redemptions`：使用兑换码给当前账号发放积分。
- `GET /health`：检查进程和 OAuth 配置状态。

桌面端调用 `/api/*` 时使用 `Authorization: Bearer <broker-session-id>`。Broker
在服务端把它替换为 WorkBuddy access token。上游响应中的 access token、
refresh token 和任务临时 token 不会返回桌面 UI。

## 手机微信扫码登录

手机扫码流程：

```text
桌面端 POST /api/qr/start
  -> 获得 WorkBuddy 官方授权 URL、login_id、只在桌面内存保存的轮询令牌
  -> 桌面渲染二维码
手机微信扫一扫
  -> 直接打开 WorkBuddy 官方 OAuth 授权页
  -> 用户在手机上确认授权
WorkBuddy -> Broker /oauth/callback
  -> Broker 暂存短期会话
桌面轮询 /api/qr/status/{login_id}
  -> 用轮询令牌领取会话并写入 Windows 凭据库
```

二维码包含 WorkBuddy 官方授权 URL、`client_id`、回调地址和随机 `state`，不包含
access token、refresh token、轮询令牌或 `client_secret`。扫码不会先经过 Broker
页面，因此手机可以直接进入 WorkBuddy 登录/授权界面。登录请求有效期为 10 分钟，
完成后只能由持有轮询令牌的桌面端领取。

这里的“微信扫码”是手机微信扫描二维码后进入 **WorkBuddy 官方 OAuth 授权页**，
微信账号识别和授权确认由 WorkBuddy 页面完成。本工程不自行实现微信 OAuth，
也不需要额外申请微信 AppID。如果 WorkBuddy 授权页在微信内置浏览器中不可用，
桌面端仍提供“使用电脑浏览器登录”作为兼容入口。

## 必要配置

先在 WorkBuddy 开放平台申请“硬件接入”类应用，并配置回调地址：

```text
https://你的 Broker 域名/oauth/callback
```

当前申请以下 Scope：

```text
user.profile.readable
user.task.invokable
user.task.readable
user.credit.exchange
```

如果不需要兑换码发放积分，可以移除 `user.credit.exchange`，并同时从
`src/main.rs` 的 `SCOPES` 中移除。

PowerShell 开发环境示例：

```powershell
$env:WORKBUDDY_BROKER_PORT = "8788"
$env:WORKBUDDY_BROKER_PUBLIC_URL = "https://broker.example.com"
$env:WORKBUDDY_CLIENT_ID = "在 WorkBuddy 平台创建应用后填写"
$env:WORKBUDDY_CLIENT_SECRET = "只在服务进程中设置，不要提交到仓库"
cargo run -p workbuddy-broker
```

手机扫码必须使用手机可访问的 HTTPS 域名；只监听 `127.0.0.1` 的 Broker 无法被
手机访问，此时桌面端会保留“使用电脑浏览器登录”。开发扫码时应使用 HTTPS
隧道或部署到已审核的测试域名。生产环境的
`WORKBUDDY_BROKER_PUBLIC_URL` 必须与实际外部 HTTPS 地址一致，否则 OAuth
`redirect_uri` 校验会失败。

桌面端普通用户不需要填写 Broker 地址。部署方可通过
`XJXB_WORKBUDDY_BROKER_URL` 为客户端指定统一服务；没有统一地址时，测试包会
自动启动与桌面端一同分发的 `workbuddy-broker.exe`。

## 部署要求

- Broker 只绑定 `127.0.0.1`，外部访问由同机 HTTPS 反向代理终止 TLS。
- 反向代理应保留 `Authorization` 和 `Content-Type`，请求体上限为 2 MB。
- `client_secret` 只从进程环境读取，不写入仓库、日志或桌面数据。
- 生产环境应增加请求速率限制、访问日志脱敏和进程级密钥注入。
- Broker 会话使用 Windows DPAPI 按当前 Windows 用户加密，保存到本地应用数据目录。
  Broker 或桌面端重启后会自动恢复会话；access token 临近过期时使用 refresh token
  自动续期。会话不会仅因桌面端关闭、软件重启或长时间未使用而失效；只有用户主动
  断开、服务端拒绝 refresh token，或没有 refresh token 且 access token 已过期时才清理。
- Token 刷新采用单航班互斥和会话版本合并，避免资料分析、模型目录等并发请求互相覆盖
  新令牌；临时刷新失败返回可重试错误，不会删除本机登录凭据。
- 开发环境可通过 `WORKBUDDY_BROKER_SESSION_PATH` 覆盖加密会话文件路径；该文件不会
  以明文保存 access token 或 refresh token。
- 桌面端“断开账号”会同时删除本地凭据和 Broker 侧会话，但不会远程撤销用户已经在
  WorkBuddy 发放的 OAuth 授权。重新登录仍由 WorkBuddy 官方授权页完成。

## 边界

WorkBuddy 公开 Open API 目前没有积分余额、积分流水或按本地模型 Token 直接扣
WorkBuddy 积分的接口。因此本工程只展示账号、任务状态和兑换结果。需要查看余额
时，请打开 WorkBuddy 官方账户页面。

ACP 流式会话仍待后续接入；本版本已具备任务创建、列表和详情查询，可在界面中
直接测试。

## 验证

```powershell
cargo +stable test -p workbuddy-broker
cargo +stable run -p workbuddy-broker
```

另开终端检查健康状态：

```powershell
Invoke-RestMethod http://127.0.0.1:8788/health
```
