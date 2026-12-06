# WorkBuddy 账号与积分接入方案

> 版本：v1.1  
> 状态：部分落地；账号登录、云端任务和兑换码通道已接入  
> 目标：使用用户自己的 WorkBuddy 账号，保留任务执行与积分结算在 WorkBuddy 云端。

> **2026-12-01 调研修订**：经核对 WorkBuddy 官方开放平台公开文档，本文原先假设的 `credits.summary`、`credits.transactions` 和直接聊天扣分接口并不存在于公开 Open API。OAuth 换票还要求服务端持有的 `client_secret`。请以 [WorkBuddy Open API 公开资料汇总](./workbuddy-openapi-findings.md) 为准；当前可行路径是 WorkBuddy 云端任务 + ACP，以及兑换码发放积分。

## 0. 当前实施状态

已实现：

- `apps/workbuddy-broker`：OAuth 授权码换票、Token 刷新、用户资料、任务和兑换码 API 转发。
- 桌面端 Broker 配置、账号连接/断开、资料读取、云端任务创建/列表/详情、兑换码发放积分。
- 手机微信扫码登录：桌面展示二维码，手机完成 WorkBuddy 官方 OAuth 授权，桌面轮询领取短期会话。
- 桌面端只保存短期 Broker 会话，`client_secret`、access token 和 refresh token 不进入桌面数据或 UI。
- 桌面端递归移除上游响应中的 Token 字段，避免任务临时 Token 被显示或写入业务数据。

已实现：

- Broker 会话使用 Windows DPAPI 加密持久化；Broker 或桌面端重启后自动恢复，并在 access token 临近过期时刷新。

尚未实现：

- ACP SSE + JSON-RPC 流式任务结果和产物同步。
- 实时积分余额、积分流水和本地模型调用直接扣 WorkBuddy 积分。

扫码登录的“微信”能力由 WorkBuddy 官方 OAuth 授权页承载。公开 Open API 没有
独立的微信 OAuth Scope 或微信登录接口，因此本工程不保存微信密码、不接入非公开
微信登录协议。手机经微信打开授权页后，仍由 WorkBuddy 完成账号识别与授权确认。

因此，下文第 2 节之后的“积分胶囊、预占、扣减、退款”和 WebView 云桥属于历史
目标设计，不代表当前公开 Open API 已具备相应契约。当前界面明确显示“公开 API
不提供实时积分余额”，兑换码只用于向账号发放积分。

## 1. 目标设计原则

1. **账号积分以 WorkBuddy 云端为准。** 本地数据库只保存缓存和审计镜像，不允许在断网时继续扣减本地余额后“假装”模型调用成功。
2. **模型只通过官方 SDK。** Rust 不直接调用模型厂商接口，不手拼云端 LLM 路径。
3. **登录凭据不进入业务数据。** 当前实现中 `client_secret`、access token 和 refresh token 只存在 Broker 服务端；桌面端只保存短期 Broker 会话。未来采用 SDK/WebView 时，同样不得把云端凭据写入业务数据或日志。
4. **先预检、再调用、后结算。** 任务开始前判断额度，调用完成后按云端返回的实际用量结算；失败或中断必须退款或进入待对账。
5. **全部写操作可审计。** 每次调用必须带 `run_id`、`step`、`request_id` 和幂等键，防止重试造成重复扣费。
6. **积分耗尽立即进入只读。** 浏览、搜索、复习和导出继续可用；采集整理和在线 Agent 停止。

## 2. 当前基础

现有工程已经具备以下基础：

- `apps/desktop`：Tauri v2 宿主和桌面 UI。
- `crates/sc-gateway`：模型能力选择、流式聚合、错误映射和重试策略。
- `crates/sc-store`：`credit_ledger`、余额头、冲正、待补记和对账模型。
- `crates/sc-agent`：预算端口、步数上限、确认挂起和运行轨迹。
- `docs/architecture.md`：隐藏 WebView 云桥和 SDK Origin 约束。

当前缺口是：

- 没有可加载 WorkBuddy SDK 的发布域名。
- 没有官方 SDK 初始化和鉴权示例。
- 没有积分查询、扣费、账单或用量回执的正式契约。

## 3. 总体架构

```text
┌─────────────────────────────────────────────────────────────┐
│ Tauri 主窗口                                                 │
│ 积分胶囊 · 账户状态 · 明细抽屉 · 只读提示                      │
└───────────────────────┬─────────────────────────────────────┘
                        │ Tauri command
┌───────────────────────▼─────────────────────────────────────┐
│ Rust CreditService                                           │
│ 账户缓存 · 预估 · 预占 · 结算 · 退款 · 对账 · 只读闸门          │
└───────────────┬───────────────────────────┬─────────────────┘
                │                           │
┌───────────────▼────────────┐   ┌──────────▼─────────────────┐
│ sc-store Ledger            │   │ sc-gateway                 │
│ 本地审计镜像 / pending      │   │ 模型能力 / 重试 / 流聚合     │
└────────────────────────────┘   └──────────┬─────────────────┘
                                            │ RPC
┌───────────────────────────────────────────▼─────────────────┐
│ 隐藏 WebView                                                │
│ 发布域名 + bridge.js + WorkBuddy 官方 SDK                    │
│ auth.session · models.list · llm.chat · credits.*（待确认）   │
└───────────────────────────────────────────┬─────────────────┘
                                            │ HTTPS
                                  ┌─────────▼─────────┐
                                  │ WorkBuddy Cloud   │
                                  │ Auth / LLM / 积分  │
                                  └───────────────────┘
```

## 4. Bridge 契约

### 4.1 必须向 WorkBuddy 方确认的接口

以下能力是方案落地的前置条件。实际方法名以官方 SDK 为准，业务层只依赖适配后的稳定接口。

| 能力 | 期望返回 | 用途 |
| --- | --- | --- |
| 当前会话 | `userId`、账号状态、过期时间 | 判断是否登录 |
| 账户计划 | 套餐、月度额度、重置时间 | 显示账户信息 |
| 当前积分 | 总额、已用、预占、剩余、单位 | 顶栏与闸门 |
| 积分明细 | 时间、任务、用量、变动、请求 ID | 明细抽屉和对账 |
| 聊天用量回执 | input/output tokens、credit、requestId | 单次结算 |
| 积分错误码 | `auth_`、`quota_`、`request_` | 只读与失败处理 |

如果 SDK 只返回模型文本而不返回实际积分，必须先向平台确认计费口径；不能用固定本地价格猜测后直接显示为真实账单。

### 4.2 建议 Rust ↔ JS RPC

```text
Rust -> JS: sb:rpc { id, method, params }
JS -> Rust: sb_rpc_chunk { id, delta }
JS -> Rust: sb_rpc_reply { id, ok, result }
JS -> Rust: sb_rpc_error { id, cloudCode, requestId, retryAfterMs }
```

建议方法：

```text
auth.session
models.list
llm.chat
credits.summary
credits.transactions
```

Bridge JS 只负责：

- 初始化一次官方 SDK。
- 转发方法调用和流式分片。
- 收集云端 `requestId`。
- 不上传业务数据到其他第三方。

重试、预算和只读判断由 Rust 完成。

## 5. 账户与登录

### 5.1 首次登录

1. 用户首次使用在线 Agent 时，打开隐藏 WebView。
2. WebView 只加载已审核的 WorkBuddy 发布域名。
3. 用户在官方页面完成登录。
4. Bridge 调用 `auth.session` 获取脱敏账号标识。
5. Rust 拉取套餐和积分摘要。
6. UI 显示剩余积分后开放在线模型功能。

### 5.2 本地账户缓存

只保存：

- 用户 ID 的不可逆摘要。
- 展示名称和套餐名称。
- 额度周期、剩余积分、最后同步时间。
- 当前登录状态。

不得保存：

- Cookie。
- Session Token。
- 密码。
- 支付凭据。
- SDK 原始授权对象。

### 5.3 登出

1. 调用官方 SDK 登出。
2. 删除 Bridge 会话。
3. 删除 Rust 侧账户缓存。
4. 把在线 Agent 切回只读/本地模式。
5. 保留业务知识数据，除非用户另有删除要求。

## 6. 积分生命周期

### 6.1 状态

```text
unknown -> syncing -> ready
                    -> low
                    -> exhausted
                    -> auth_required
                    -> offline
                    -> reconciling
```

| 状态 | 在线 Agent | 本地知识功能 |
| --- | --- | --- |
| `ready` | 可用 | 可用 |
| `low` | 可用，但每次提示预计消耗 | 可用 |
| `exhausted` | 禁用 | 可用 |
| `auth_required` | 禁用 | 可用 |
| `offline` | 禁用或使用明确标注的本地模式 | 可用 |
| `reconciling` | 暂停新任务 | 可用 |

### 6.2 一次模型调用

```text
用户发起任务
  -> 读取云端积分摘要
  -> 估算本次最大消耗
  -> 若不足，阻止并提示充值
  -> 生成 idempotencyKey
  -> 调用 llm.chat
  -> 接收流式结果
  -> 获取实际 credit 与 requestId
  -> 结算本地审计记录
  -> 刷新积分摘要
```

### 6.3 预占

若官方 SDK 提供积分预占：

1. 使用 `run_id + step + idempotencyKey` 预占。
2. 实际结算后释放差额。
3. 任务失败且未产生用量时全额释放。

如果官方 SDK 没有预占能力：

1. 本地只保存“估算值”，不能冒充真实预占。
2. 调用前要求剩余积分高于安全阈值。
3. 调用后以云端实际账单为唯一结算依据。

### 6.4 幂等与重试

- 同一个 `requestId` 不得重复入账。
- `gateway_` / `model_` 最多重试两次。
- 重试必须复用同一个幂等键。
- `auth_` 不重试。
- `quota_` 不重试，立即进入只读。
- 流式中断时保存 partial 状态，启动后查询云端账单再结算。

## 7. 本地账本扩展

现有 `sc-store::ledger` 已有扣减、冲正、pending、汇总和对账能力，需要增加 WorkBuddy 来源字段：

```text
provider             workbuddy
provider_account_id  账号摘要
provider_period      额度周期
provider_request_id  云端请求 ID
provider_tx_id       云端账单 ID（若有）
usage_input_tokens
usage_output_tokens
credit_estimate
credit_actual
state                reserved / settled / refunded / pending
```

约束：

- `credit_actual` 只能来自云端回执或对账结果。
- `credit_estimate` 仅用于 UI 预警。
- 无 `provider_request_id` 的结算记录不得标记为最终状态。
- 本地账本与云端不一致时，以云端为准并生成调整记录。

## 8. 应用重启与断点恢复

应用启动时执行：

1. 检查 Bridge 会话。
2. 拉取账号和当前积分。
3. 查询未结算的 `pending` 记录。
4. 按 `requestId` 查询云端用量。
5. 结算或退款。
6. 对账完成前阻止新的高消耗任务。

如果云端暂时不可达：

- 保留 `pending`，不伪造成功。
- 允许本地浏览、复习、搜索和导出。
- 在线 Agent 显示“待对账”。

## 9. UI 方案

### 9.1 顶栏积分胶囊

正常：

```text
WorkBuddy · 剩余 1,240 / 2,000
```

低额度：

```text
WorkBuddy · 剩余 310 · 16%
```

耗尽：

```text
WorkBuddy · 积分不足
```

点击胶囊打开明细抽屉。

### 9.2 明细抽屉

- 当前套餐和额度周期。
- 总额、已用、预占、剩余。
- 按天聚合。
- 按任务聚合。
- 单步工具明细。
- `requestId` 和云端账单状态。
- “刷新账单”和“重新登录”。

### 9.3 只读态

积分耗尽或登录失效时：

- 浏览、搜索、收藏、复习、导出保持可用。
- 在线整理按钮改为“积分不足”或“请重新登录”。
- 不弹出污染现有内容的假结果。

## 10. Agent 集成

Agent 的预算端口改为读取 `CreditService`：

```text
precheck(run_id, step)
  -> ready: 继续
  -> low: 继续，但提示预计消耗
  -> exhausted/auth_required/offline: 停止
```

每次工具调用记录：

```text
run_id
step
tool
duration_ms
credit_estimate
credit_actual
request_id
ok
```

任务中途积分不足：

1. 停止新步骤。
2. 保留所有已完成步骤。
3. 显示实际剩余积分。
4. 提供充值后从检查点继续的入口。

## 11. 安全要求

- Bridge 只允许精确发布 Origin。
- 禁止 WebView 任意导航和打开 devtools。
- IPC 只接受方法白名单和 schema 校验。
- 日志不输出 Session、积分凭证、prompt 或正文全文。
- 积分请求 ID 可记录，但账号 Token 不可记录。
- API Key 通道与 WorkBuddy Session 通道不得混用。
- WorkBuddy 在线模式启用后，模型请求不得绕过 Bridge 直连其他厂商。

## 12. 实施阶段

### 阶段 A：契约确认

需要 WorkBuddy 提供：

- 发布域名。
- 官方 SDK 加载和初始化方式。
- 登录态读取方式。
- 模型能力接口。
- 积分摘要、明细和回执接口。
- 错误码表。
- SDK 版本和更新策略。

产出：一页能力验证报告，不写业务 UI。

### 阶段 B：Bridge 原型

- Tauri 隐藏 WebView。
- 精确 Origin capability。
- `auth.session` 与 `models.list`。
- Rust ↔ JS RPC 超时和取消。

验收：能显示登录账号与模型能力，不产生积分调用。

### 阶段 C：积分只读

- 拉取余额、套餐和明细。
- 顶栏胶囊与明细抽屉。
- 缓存、过期和重连。

验收：本地显示与云端账单一致。

### 阶段 D：模型调用与账单

- 单次 `llm.chat`。
- requestId、幂等键和实际 credit 回执。
- 低额度、耗尽、认证失效。

验收：一次调用对应一条最终账本记录，刷新后无重复。

### 阶段 E：Agent 与恢复

- 预算端口接积分服务。
- pending 对账。
- 中断恢复。
- 多 Agent 汇总共用同一运行额度。

验收：中途断网、强杀应用和平台重试均不会重复扣费。

## 13. 验收用例

| ID | 场景 | 期望 |
| --- | --- | --- |
| WB-01 | 未登录点击在线 Agent | 引导登录，不调用模型 |
| WB-02 | 登录成功 | 显示套餐、余额和周期 |
| WB-03 | 余额充足 | 调用成功并生成一条结算记录 |
| WB-04 | 余额低于阈值 | 提示预估消耗，不静默继续 |
| WB-05 | 余额耗尽 | 在线写操作只读，本地功能可用 |
| WB-06 | `auth_` 错误 | 不重试，要求重新登录 |
| WB-07 | `gateway_` 错误 | 最多重试两次，幂等键不变 |
| WB-08 | 流式中断 | 保留部分结果，pending 对账 |
| WB-09 | 应用被杀后重启 | 不重复扣费，可继续任务 |
| WB-10 | 云端余额与本地不一致 | 云端覆盖本地，生成调整记录 |
| WB-11 | 退出登录 | 清会话和账号缓存，保留知识数据 |
| WB-12 | 网络离线 | 不伪造模型结果，本地功能可用 |

## 14. 不在本方案内

- 代用户购买或自动充值积分。
- 保存支付卡信息。
- 绕过 WorkBuddy 登录、配额或计费规则。
- 在其他模型厂商通道上伪装 WorkBuddy 积分。
- 自建代理服务或修改 SDK 协议。

## 15. 需要用户提供的最小资料

```text
WorkBuddy 发布域名：
官方 SDK 文档或加载地址：
SDK 初始化示例：
登录态读取示例：
积分余额接口：
积分明细接口：
模型调用的积分回执示例：
错误码表：
```

资料到位后，先完成阶段 A–C，再接入真实 Agent 工具循环。
