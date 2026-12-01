# WorkBuddy 插件登录回退

## 适用场景

当 WorkBuddy 开放平台应用尚未审核通过，没有可用的 `client_id` 和
`client_secret` 时，星际学伴使用 WorkBuddy 自身的插件登录协议完成账号接入。
该路线不需要申请开放平台应用权限，也不在桌面端保存插件密钥。

## 协议

```text
POST https://www.codebuddy.cn/v2/plugin/auth/state?platform=workbuddy
  -> { state, authUrl }
用户打开或扫描 authUrl
GET  https://www.codebuddy.cn/v2/plugin/auth/token?state=...
  -> accessToken / refreshToken / 到期信息
GET  https://www.codebuddy.cn/v2/plugin/account
  Authorization: Bearer ACCESS_TOKEN
  -> 用户资料
```

星际学伴的 Broker 持有 state 和 Token，只向桌面端返回短期 Broker 会话。
二维码不包含 Token。插件 Token 仅存在于 Broker 内存，不写桌面数据文件。

## 与开放平台路线的区别

| 能力 | 插件登录 | 开放平台 OAuth |
| --- | --- | --- |
| 账号扫码登录 | 可用，无需应用审核 | 可用，需要应用审核 |
| 用户资料 | 可用 | 可用 |
| 云端任务 API | 不保证可用 | 可用 |
| 兑换码积分 | 不支持 | 可用 |
| 模型目录与资料分析 | 可用，按账号额度和模型倍率计费 | 可用 |

因此插件登录是账号接入的回退路线。云端任务和兑换码仍需后续取得开放平台
权限；不应把它们伪装成插件登录已经具备的能力。

## 来源与许可

协议路径和字段兼容策略参考了 MIT 许可的公开插件
[`dsh-connect-workbuddy`](https://github.com/dingminhua/dsh-connect-workbuddy)
版本 `5.35.1`，Copyright (c) 2026 LaoDing。

本工程按其 MIT 许可学习登录协议并独立实现 Rust 版本，没有复制其凭据存储格式，
也没有读取该插件或 WorkBuddy 桌面端的本地账号文件。
