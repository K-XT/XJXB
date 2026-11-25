# 种子大纲数据（T-19）

## 格式
UTF-8 / LF；首行 `version=1`；`#` 开头为注释；每条记录 6 字段，单空格分隔：
`node=… parent=… title=… depth=… order=… path=…`。`parent=none` 表示根；`path` 用 `>` 连接根到自身。

## ID 规则
`fw-<io|py|ee>`、`fw-<dom>-NN`、`fw-<dom>-NN-MM`。只追加不改写；新领域分配新 2 字母代号。

## 冻结
`framework.txt` 是唯一真相源，只读、人工维护；变更须走新任务并重算指纹。

## 对接口径
投影为 `View`：`tree_version=1`、`links=[]`、`edges=[]`；根 `depth=1`；`path.len()==depth`。
文件字段与 `Node` 映射：`node→node_id`、`parent→parent_id`、`title→title`、`depth→depth`、`order→order_key`、`path→path`。
与 `fixtures/tree/rt07` 物理隔离，不互相覆盖。

## 禁用词
URL/域名、`api_key`/`apiKey`/`createWorkBuddyCloud`/`/.cloud/llm/`、绝对路径、emoji、控制字符、全角空格、机构/讲师/品牌名、真题原文。

## 变更流程
改标题 → 重写记录 → 重跑校验 → 重算 `sha256` → 更新 `expected.txt`。
