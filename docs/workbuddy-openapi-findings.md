# WorkBuddy Open API 公开资料汇总

> 调查日期：2026-12-01  
> 来源：WorkBuddy 官方开放平台公开文档  
> 结论：可以接入 WorkBuddy 账号与云端任务，但不能仅凭公开 Open API 在桌面端直接查询或扣减任意模型的积分。

## 1. 官方入口

| 内容 | 地址 |
| --- | --- |
| WorkBuddy 官网 | <https://www.workbuddy.cn/> |
| WorkBuddy 帮助文档 | <https://www.workbuddy.cn/docs/workbuddy/> |
| WorkBuddy 开放平台 | <https://open.workbuddy.cn/> |
| Open API 文档 | <https://open.workbuddy.cn/docs/openapi> |
| 第三方应用与授权文档 | <https://open.workbuddy.cn/docs/third-party-app> |
| 开放平台入驻文档 | <https://open.workbuddy.cn/docs/onboarding> |
| 联系我们 | <https://open.workbuddy.cn/docs/contact> |

官方开放平台咨询邮箱：

```text
openworkbuddy@tencent.com
```

WorkBuddy 是腾讯推出的 AI Agent 办公产品。开放平台当前开放的能力包括：

- 认证授权。
- 用户资料和联系方式验证。
- PC 本地助理。
- 云端任务。
- ACP 实时会话。
- 会话产物。
- 兑换码/卡券积分发放。

## 2. 认证与授权

### 2.1 前置条件

使用 Open API 前必须：

1. 注册 WorkBuddy 开放平台开发者账号。
2. 完成企业、组织或个人认证。
3. 创建通过审核的应用。
4. 取得 `client_id` 和 `client_secret`。
5. 配置 OAuth 回调地址。
6. 申请并审核所需 Scope。

积分兑换应用只能申请积分与权益 Scope。硬件接入应用可以按业务需要申请全部 Scope。星际学伴接入云端任务时，应按“硬件接入”类应用申请。

### 2.2 OAuth 2.1 授权

发起授权：

```http
GET https://www.workbuddy.cn/openapi/v2/authorize
    ?response_type=code
    &client_id=CLIENT_ID
    &redirect_uri=REDIRECT_URI
    &scope=SCOPE
    &state=STATE
```

用户确认后，平台重定向到 `redirect_uri`：

```text
?code=AUTH_CODE&state=STATE
```

- `code` 一次性使用，有效期 10 分钟。
- `state` 必须由应用校验，防止 CSRF。
- 当前文档只描述了 authorization code 模式。

### 2.3 换取 Access Token

```http
POST https://www.workbuddy.cn/openapi/v2/token
Content-Type: application/x-www-form-urlencoded

grant_type=authorization_code
&code=AUTH_CODE
&redirect_uri=REDIRECT_URI
&client_id=CLIENT_ID
&client_secret=CLIENT_SECRET
```

响应：

```json
{
  "access_token": "...",
  "token_type": "Bearer",
  "expires_in": 3600,
  "refresh_token": "...",
  "scope": "user.profile.readable user.task.readable",
  "open_id": "op_..."
}
```

- `access_token` 有效期 3600 秒。
- `refresh_token` 有效期 60 天。
- 刷新同样调用 `/openapi/v2/token`，使用 `grant_type=refresh_token`。

### 2.4 关键安全限制

官方明确要求：

- `client_secret` 严禁放在前端或桌面客户端代码中。
- `client_secret` 只能在服务端使用。
- `refresh_token` 也不能暴露在客户端代码中。

这意味着**桌面应用不能安全地独立完成完整 OAuth 换票流程**。

要合规接入，必须满足以下任一条件：

1. 增加一个只负责 OAuth 换票和刷新 Token 的服务端组件。
2. WorkBuddy 为纯桌面应用提供并正式开放 Device Authorization Flow 或 PKCE 公共客户端模式，并书面确认。

公开文档的错误表提到了 `device_auth`，但没有公开完整的设备授权接口说明，不能据此自行实现。

## 3. Scope

官方公开的 Scope：

| Scope | 能力 |
| --- | --- |
| `user.profile.readable` | 读取昵称和头像 |
| `user.contact.readable` | 验证提供的手机号是否属于当前用户 |
| `user.credit.exchange` | 使用卡券或兑换码为用户发放积分 |
| `user.task.invokable` | 创建并执行云端任务 |
| `user.task.readable` | 读取云端任务列表和详情 |
| `user.localassistant.invokable` | 向用户 PC 本地助理发送消息 |
| `user.localassistant.readable` | 读取本地助理状态和历史 |

星际学伴推荐的最小 Scope：

```text
user.profile.readable
user.task.invokable
user.task.readable
```

如果要在星际学伴内使用兑换码发放积分，再增加：

```text
user.credit.exchange
```

只有确实需要和用户 PC 上已安装的 WorkBuddy 本地助理通信时，才增加：

```text
user.localassistant.invokable
user.localassistant.readable
```

## 4. 已确认的 Open API

### 4.1 用户资料

```http
GET https://www.workbuddy.cn/openapi/v2/user/profile
Authorization: Bearer ACCESS_TOKEN
```

Scope：`user.profile.readable`

响应包含：

```json
{
  "nickname": "...",
  "avatar": "..."
}
```

### 4.2 联系方式验证

```http
POST https://www.workbuddy.cn/openapi/v2/user/phoneverification
```

Scope：`user.contact.readable`

请求：

```json
{
  "phone_number": "+8613812345678"
}
```

响应只返回是否匹配，不返回真实手机号：

```json
{
  "matched": true
}
```

### 4.3 创建云端任务

```http
POST https://www.workbuddy.cn/openapi/v2/tasks
Authorization: Bearer ACCESS_TOKEN
Content-Type: application/json
```

Scope：`user.task.invokable`

请求：

```json
{
  "prompt": "帮我看下明天的天气如何",
  "name": "明天天气"
}
```

响应：

```json
{
  "task_id": "...",
  "status": "working",
  "name": "明天天气",
  "link": "https://.../acp",
  "token": "sk-sandbox-...",
  "expire_at": 1786087200,
  "sandboxLink": "https://...",
  "sandboxDataLink": "https://..."
}
```

状态：

```text
CREATING / idle / planning / working / pending /
completed / failed / archived / deleted
```

### 4.4 查询任务

```http
GET https://www.workbuddy.cn/openapi/v2/tasks
GET https://www.workbuddy.cn/openapi/v2/tasks/{task_id}
```

Scope：`user.task.readable`

列表最多每页 100 条。列表不返回 ACP Token，详情可用于获取新的 Link 和 Token。

### 4.5 ACP 会话

拿到云端任务返回的 `link` 和 `token` 后：

- `GET {link}`：SSE 长连接，接收流式消息。
- `POST {link}`：JSON-RPC 2.0，发送对话和工具调用。
- 请求使用 `Authorization: Bearer {token}`。
- 响应头中的 `Acp-Connection-Id` 用于关联发送通道与 SSE 通道。
- Token 失效时重新查询任务详情换取新 Token。

### 4.6 PC 本地助理

```http
GET  https://www.workbuddy.cn/openapi/v2/localassistant
POST https://www.workbuddy.cn/openapi/v2/localassistant/message
GET  https://www.workbuddy.cn/openapi/v2/localassistant/message
```

用于查询用户 PC 上 WorkBuddy 本地助理是否在线、发送任务及读取消息历史。

这条通道要求用户 PC 端 WorkBuddy 已登录且在线，不适合作为离线主通道。

### 4.7 兑换码/卡券发积分

```http
POST https://www.workbuddy.cn/openapi/v2/redemptions
Authorization: Bearer ACCESS_TOKEN
Content-Type: application/json
```

Scope：`user.credit.exchange`

单码模式：

```json
{
  "code": "CODE-OPER-8888",
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

双码模式：

```json
{
  "gift_key": "GK-000001",
  "gift_code": "CODE-XXX",
  "request_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

响应：

```json
{
  "status": "success",
  "flow_no": "flow-2026072912345",
  "credits": 100,
  "open_id": "pairwise-open-id-xxx"
}
```

注意：这是**给当前用户发放积分**，不是查询余额，也不是从用户积分中扣费。

## 5. 公开 API 未提供的能力

官方公开 Open API 目录中没有：

- 查询 WorkBuddy 当前积分余额。
- 查询积分消费流水。
- 对任意本地模型调用按 Token 扣减 WorkBuddy 积分。
- 使用 WorkBuddy 积分直接调用底层聊天模型。
- 桌面公共客户端 OAuth/PKCE 的完整公开文档。

因此不能实现“桌面软件直接显示 WorkBuddy 剩余积分”或“本地每次模型调用直接消耗 WorkBuddy 积分”的宣传。

## 6. 可行的积分接入模型

### 方案 A：使用 WorkBuddy 云端任务

推荐作为主方案。

```text
用户在星际学伴内完成任务目标
  -> 星际学伴创建 WorkBuddy 云端任务
  -> WorkBuddy 使用用户账号执行任务
  -> 星际学伴通过 ACP 接收流式结果和产物
  -> 费用由 WorkBuddy 按其账户规则结算
```

优点：

- 合规使用 WorkBuddy 账号能力。
- 任务执行和积分结算留在 WorkBuddy。
- 不需要猜测积分单价。

限制：

- 依赖 WorkBuddy 云端任务能力和账号额度。
- 公开 API 不返回账户剩余积分，星际学伴只能显示任务状态，不能显示实时余额。
- 需要服务端组件保存 `client_secret` 和刷新 Token。

### 方案 B：调用用户 PC 本地助理

```text
星际学伴 -> WorkBuddy Open API -> 用户 PC 本地助理
```

适合用户电脑已登录 WorkBuddy 的场景，但依赖本地助理在线。

### 方案 C：只接入积分兑换

使用 `user.credit.exchange` 通过卡券或兑换码给用户发放积分。

这适合硬件购买赠送积分、活动兑换等场景，不适合作为模型的实时扣费协议。

## 7. 星际学伴需要的最小改造

### 7.1 服务端认证代理

新增一个极小的认证服务，职责仅限：

- 接收 OAuth `code`。
- 使用 `client_id + client_secret` 换取 Token。
- 刷新 Token。
- 只把短期 Broker 会话标识返回桌面端，不返回 WorkBuddy access token 或 refresh token。
- 手机扫码登录采用“桌面生成 WorkBuddy 官方授权二维码 + 手机直接进入 WorkBuddy OAuth 授权页 + Broker 接收回调 + 桌面轮询领取会话”的流程，不把 OAuth 回调指向手机本机回环地址。

不得承担：

- 知识库存储。
- Agent 推理。
- 内容解析。
- 用户正文分析。

这已经超出“纯本地桌面”边界，需要单独的安全和部署决策。

### 7.2 Desktop WorkBuddy Task Gateway

Rust 侧新增：

- OAuth AccountService。
- 云任务 TaskGateway。
- ACP SSE + JSON-RPC 客户端。
- 任务产物同步。
- Token 过期刷新。
- 错误映射。

### 7.3 UI

可显示的 WorkBuddy 信息：

- 登录账号昵称和头像。
- 云端任务状态、名称和更新时间。
- 任务产物和总结。
- WorkBuddy 当前套餐/积分需要引导用户打开官方账户页面查看。

不可伪造显示“积分余额”或“本次消耗 N 积分”，除非后续开放对应 API。

## 8. 账号特定内容仍需你完成

以下内容只能由你使用自己的 WorkBuddy 账号获取或申请：

- 开放平台开发者登录。
- 实名认证/企业认证。
- 创建应用。
- 获取 `client_id`。
- 获取仅展示一次的 `client_secret`。
- 配置回调域名。
- 申请 `user.profile.readable / user.task.invokable / user.task.readable` Scope；需要兑换码时增加 `user.credit.exchange`。
- 应用审核通过。

不要把 `client_secret` 或 `refresh_token` 发到聊天里。建议在 WorkBuddy 平台创建应用并生成密钥，然后由你部署的认证代理直接读取环境变量。

## 9. 当前结论

可以做：

- WorkBuddy 账号 OAuth 登录。
- 创建和查询 WorkBuddy 云端任务。
- ACP 实时接收任务结果。
- 读取用户昵称和头像。
- 使用兑换码为账号发放积分。

暂时不能做：

- 读取当前积分余额。
- 在本地模型中直接扣 WorkBuddy 积分。
- 纯桌面端安全完成 OAuth 换票。

正式实施前需要先确认一条外部依赖：是否允许增加一个仅负责 OAuth 换票的服务端代理，或者 WorkBuddy 是否能提供正式的桌面公共客户端授权流程。

## 10. 可直接发送给官方的咨询邮件

收件人：

```text
openworkbuddy@tencent.com
```

主题：

```text
申请 WorkBuddy Open API 接入：Windows 桌面应用、云端任务与积分能力咨询
```

正文模板：

```text
您好：

我们正在开发 Windows 桌面知识管理应用“星际学伴”，希望接入 WorkBuddy
账号和云端任务能力。应用使用 Tauri/Rust，本地承担知识库、文件解析和
用户确认流程，不打算复制 WorkBuddy 的模型能力。

拟申请：
1. 硬件接入类第三方应用；
2. Scope：user.profile.readable、user.task.invokable、user.task.readable；
3. 创建云端任务、查询任务状态及通过 ACP 接收流式结果。

请协助确认以下接口能力：
1. 是否有正式面向桌面公共客户端的 Device Authorization Flow 或 PKCE 模式，
   使桌面端无需保存 client_secret？
2. 如果没有，官方推荐的 OAuth 换票服务端最小部署方案是什么？
3. 当前公开接口能否查询用户 WorkBuddy 积分余额和积分消费流水？
4. 创建云端任务时，积分由 WorkBuddy 账户按什么规则结算？调用方如何获取
   单任务积分消耗回执？
5. 回调 URI 是否支持已验证的 HTTPS 服务端地址？是否支持本地回环回调？
6. 创建应用、申请 Scope 和审核预计需要哪些资质与时间？

我们不会在桌面安装包、日志或聊天中保存/传递 client_secret、
refresh_token 或用户登录凭证。

请提供应用注册入口、审核资料清单和相关接口说明。谢谢。
```
