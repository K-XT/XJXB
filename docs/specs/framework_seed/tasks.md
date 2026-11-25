# T-19 任务清单（种子大纲只读数据资产）

> 输入：`docs/specs/framework_seed/spec.md`（597 行；44 `FS-E` / 14 `FS-A` / 14 `FS-Q` 全采信推荐 A / 12 `FS-G`）、`design.md`（575 行；3 文件 / 51 节点 / 行式 `key=value` / 根 `depth=1` / 5 组校验命令 / 9 风险）。
> 只读上游：`docs/specs/sc_tools/tree/tasks.md`（任务卡模式）、`docs/specs/workspace_skeleton/spec.md` §5.5.1-7（L6 仅 `.txt/.md`，`.yaml/.yml/.csv` 不允许）、`docs/todo.md:74` T-19、`docs/project-overview.md:65` F5。
> 本文只做**任务规划**：不写数据、不写 `.rs/.py/.sh`、不改 `spec.md`/`design.md` 及任何既有文档；数据由执行阶段按本清单落盘。
> 规模：**4 组 / 10 步 / ≤200 行**；数据 **3 文件 / ≤200 行 / ≤12 KiB**。

## 0. 执行口径

### 0.A 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增（数据） | `fixtures/framework/{framework.txt,expected.txt,README.md}` | **恰 3 个**，不得加第 4 个；后缀仅 `.txt/.md` |
| 允许新增（文档） | `docs/specs/framework_seed/{tasks.md,report.md}` | 本文件与 3.3 报告 |
| 允许回填 | `docs/todo.md` 第 **74** 行 | 仅状态与进度两列 |
| 禁止 | `Cargo.toml`、`Cargo.lock`、`scripts/**`、`crates/**` | 零 diff；不改白名单/`owner_task`；不加 crate 与依赖 |
| 禁止 | `fixtures/{web,docs,images,kp,tree}`、`docs/specs/**` 既有文件 | 零 diff；`fixtures/tree/rt07` 不替换、不复制（`FS-Q-12`） |
| 禁止 | `serde`/`regex`/`sha2`/`yaml`/`pandas`/临时脚本 | 校验只用 `python3` 标准库内联 + 只读 shell |

### 0.B 预算与冻结口径

| 文件 | 行预算 | 字节预算 | 设计值 |
| --- | --- | --- | --- |
| `framework.txt` | ≤60 | ≤8,192 | 53 行（`version=1` + 1 `#` + 51 记录） |
| `expected.txt` | ≤10 | ≤1,024 | 10 行（10 键） |
| `README.md` | ≤40 | ≤3,072 | ≈34 行 |
| 合计 | **≤200** | **≤12,288** | ≈97 行 / ≈7.6 KiB |

- 冻结值：51 = 3 根 + 12 二级 + 36 三级；每领域 17；根 `depth=1`、`path.len()==depth`；`order` 步长 10；标题 ≤24 Unicode 字符；同一 `parent` 下标题归一唯一。
- `expected.txt` 按用户口径 **10 键**（design §2.4.4 为 6 键，扩 4 键）→ 偏差 `D-19-07` 在 3.3 登记。
- 零代码：不新增 `.rs/.py/.sh/.js`，不跑 `cargo`，不改既有夹具。

### 0.C 组链与需求覆盖

1. 组链固定 0 → 1 → 2 → 3；组 1 每步先写后自检，2.1 未通过不得进入组 3；组 1 期间 `expected.txt` 的 `sha256` 视为草稿。
2. `FS-A` 覆盖：A-01→3.1；A-02→2.3；A-03→2.3；A-04/05/06→2.1；A-07→3.2；A-08/09→3.2（本轮「未验证」）；A-10→2.2；A-11→G-09；A-12→2.2；A-13→2.2/3.3；A-14→2.1。
3. `FS-E` 簇覆盖：01/02→3.1；03/08/09→2.2；04/05/06/07→2.2；10–19→1.1/2.1；20–33→1.1/2.1；34–40→3.2；41–44→2.1。

## 1. 组 0 · 前置只读（1 步）

### 0.1 基线只读核对

- **文件**：只读 `docs/specs/framework_seed/{spec,design}.md`、`docs/todo.md:74`、`fixtures/`、`Cargo.toml`、`Cargo.lock`、`scripts/scverify/contracts.py:1100-1107`。
- **职责**：锁定 HEAD/工作区、`fixtures/framework` 缺失、L6 白名单、51 口径与上游条款计数。
- **模板/键值**：无（0 行改动）。
- **行数上限**：0 行。
- **验证**：`git rev-parse --short HEAD`；`git status --short`；`ls fixtures/`；`test -d fixtures/framework && echo exists || echo absent`；`sed -n '74p' docs/todo.md`；`grep -c '^| FS-E-' docs/specs/framework_seed/spec.md`；`wc -l fixtures/tree/rt07/*`；`sed -n '1100,1107p' scripts/scverify/contracts.py`。
- **判据**：HEAD=`74c8899`；工作区仅本 `tasks.md` 未提交；`fixtures/framework` **absent**；`fixtures/` 仅 `docs/images/kp/tree/web`；`FS-E=44`，`FS-A=14`/`FS-Q=14`/`FS-G=12` 与 design 头部一致；L6 允许 `.html/.json/.md/.bin/.txt/.pdf/.docx/.doc`；第 74 行 T-19「未开始 0%」；`fixtures/tree/rt07` 各 3 行（2 节点，`D-19-01`）；`Cargo.*`/`scripts/` 零 diff。

## 2. 组 1 · 数据落盘（3 步）

依赖组 0；本组只新增 3 个数据文件。组判据：三步后文件数=3、`wc -l`≈97、`wc -c`≤12,288。

### 1.1 `fixtures/framework/framework.txt`

- **文件**：`fixtures/framework/framework.txt`（新增；唯一真相源）。
- **职责**：写 1 行版本 + 1 行 `#` 注释 + 51 条 6 字段记录，顺序为「领域 `order` 升序 → 二级升序 → 三级升序」。
- **行模板**：L1 `version=1`；L2 `# framework seed: io/py/ee = 3 domains, 4 topics, 3 leaves`；L3–L53 记录：
  - 根 `node=fw-<dom> parent=none title=<领域标题> depth=1 order=<10|20|30> path=<根ID>`
  - 二级 `node=fw-<dom>-NN parent=fw-<dom> title=<二级标题> depth=2 order=<10|20|30|40> path=<根ID>><二级ID>`
  - 三级 `node=fw-<dom>-NN-MM parent=fw-<dom>-NN title=<三级标题> depth=3 order=<10|20|30> path=<根ID>><二级ID>><三级ID>`
  - `<dom>∈{io,py,ee}`；`NN=01..04`；`MM=01..03`；6 字段顺序 `node parent title depth order path`，单 ASCII 空格；ID/标题逐条取自 design §2.4.3 **冻结值**（本文件不复述 51 条数据）。
- **行数上限**：≤60 行 / ≤8,192 B（设计 53 行）。
- **验证**：`wc -l -c fixtures/framework/framework.txt`；`grep -c '^node='`；`grep -c 'parent=none'`；`grep -o '^node=[^ ]*' … | sort | uniq -d`；`grep -nE '/Users/|/home/|https?://|api_key|apiKey'`；`grep -c $'\t'`。
- **判据**：53 行、`node=`=51、`parent=none`=3、ID 重复 0；红线/绝对路径/TAB 各 0；标题无 ASCII 空格与 `>`/`|`/`=`；结构全量判定留给 2.1。

### 1.2 `fixtures/framework/expected.txt`

- **文件**：`fixtures/framework/expected.txt`（新增；派生摘要，非第二真相源）。
- **职责**：写 10 键可复算摘要，供 2.3、3.1 逐键比对。
- **键值（10 行，顺序固定）**：`nodes=51`、`roots=3`、`topics=12`、`leaves=36`、`per_domain=io=17 py=17 ee=17`、`depth_values=1,2,3`、`max_depth=3`、`order_step=10`、`sha256=<framework.txt 的 64 位小写十六进制>`、`framework_bytes=<wc -c 实测十进制>`。
- **行数上限**：≤10 行 / ≤1,024 B（恰 10 行）。
- **验证**：`shasum -a 256 fixtures/framework/framework.txt`；`wc -c < fixtures/framework/framework.txt`；`grep -cE '^(nodes|roots|topics|leaves|per_domain|depth_values|max_depth|order_step|sha256|framework_bytes)=' …`。
- **判据**：键恰 10、顺序固定、无重复；`sha256` 64 位小写且与实测一致；`framework_bytes` 与 `wc -c` 一致；其余 8 键可由 2.3 复算；不含时间戳/作者/生成器版本。

### 1.3 `fixtures/framework/README.md`

- **文件**：`fixtures/framework/README.md`（新增；人工说明，不被程序读取）。
- **职责**：5 节必填——①格式（6 字段顺序、单空格、`#` 注释、`parent=none`、`path` 的 `>`、UTF-8/LF）；②ID 规则（`fw-<io|py|ee>[-NN[-MM]]`、只追加不改写、新领域配新 2 字母代号）；③冻结声明（只读、人工维护、变更走新任务、`framework.txt` 唯一真相源）；④对接口径（`tree_version=1`、`links=[]`、`edges=[]`、根 `depth=1`、6 字段映射表、与 `fixtures/tree/rt07` 物理隔离）；⑤禁用词（URL/域名、`api_key`/`apiKey`/`createWorkBuddyCloud`/`/.cloud/llm/`、绝对路径、emoji、控制字符、全角空格、机构/讲师/品牌名、真题原文）。
- **模板/键值**：5 节标题 `## 格式` / `## ID 规则` / `## 冻结` / `## 对接口径` / `## 禁用词`；映射表 6 行（文件字段 → `Node` 字段 → 类型）。
- **行数上限**：≤40 行 / ≤3,072 B（≈34 行）。
- **验证**：`wc -l -c fixtures/framework/README.md`；`grep -c '^## '`；`grep -nE 'https?://|/Users/|/home/|20[0-9]{2}-[0-9]{2}-[0-9]{2}'`；`grep -c ']('`。
- **判据**：5 节齐；≤40 行 / ≤3,072 B；红线与日期 0；无 `](` 相对链接（不指向 `docs/specs/**`）；字段名与 spec §2 术语一致（`order` 对应 `order_key`）。

## 3. 组 2 · 校验（3 步）

依赖组 1；本组只读，不写文件、不落脚本。组判据：2.1 `passed`、2.2 四组全绿、2.3 计数与 10 键全等。

### 2.1 全量校验（`python3 -B`，一次扫描 / 全量收集）

- **文件**：只读 `fixtures/framework/framework.txt`（0 行改动）。
- **职责**：照 design §2.5.2 原文用 `python3 -B - <<'PY' … PY` 内联校验；顺序＝字段封闭 → 计数 → ID 规则/唯一 → 父存在 → 无环 → `path`/`depth` → 根三要素 → 同级标题/`order`/子数 → 每领域 17 → 禁用词；不因首错短路、不写临时文件、不修正数据。
- **模板/键值**：无（输出 `passed nodes=51 roots=3 per_domain=io:17 py:17 ee:17 max_depth=3 order_step=10 projection=51/51`，或逐条 `line=<n> field=<f> expected=<e> actual=<a>`，`actual` ≤16 字符）。
- **行数上限**：0 行；不新增 `.py`。
- **验证**：命令原文照 design §2.5.2 + 退出码；`git status --short` 前后对比；8 组篡改各跑一次。
- **判据**：正样本首行以 `passed ` 开头并含上述 6 项；ID 唯一、父子存在、`depth={1,2,3}`、`path.len()==depth` 51/51、同级标题唯一、`order` 步长 10、恰 3 根、无环；**≥8 组篡改 8/8 `rejected`**（N1 `depth=4`、N2 重复 ID、N3 `order=15`、N4 `path` 改中项、N5 标题 27 字、N6 根 `depth=0`、N7 同级重名、N8 成环），每条含四要素；3 类违规样本返回 ≥3 条（不短路）；前后 `git status` 相同。

### 2.2 4 组只读 shell（体积 / 编码 / 指纹 / 零变更）

- **文件**：只读 `fixtures/framework/**` 与 git 索引（0 行改动）。
- **职责**：4 组只读命令复核体积、编码、指纹与零变更；不写缓存、不用临时文件。
- **命令/键值（4 组）**：A `find fixtures/framework -type f | sort; wc -l -c fixtures/framework/*`；B `file fixtures/framework/*; grep -c $'\r' fixtures/framework/*; grep -c $'\t' fixtures/framework/*; tail -c1 fixtures/framework/framework.txt | od -An -c`；C `shasum -a 256 fixtures/framework/*`（macOS 无 `sha256sum`，用等价替代并注明）；D `git status --short; git diff --stat crates/ Cargo.toml Cargo.lock scripts/; grep -cE '/Users/|/home/|https?://|api_key|apiKey|createWorkBuddyCloud|/\.cloud/llm/' fixtures/framework/*`。
- **行数上限**：0 行改动。
- **验证**：A–D 原文 + 退出码；C 组连续两次。
- **判据**：A 恰 3 文件、合计 ≤200 行 / ≤12,288 B；B 三文件均 `UTF-8 text`、CR=0/TAB=0、末尾 `\n`；C 两次指纹相同且等于 `expected.txt` 的 `sha256`；D 仅 3 个新增、`git diff --stat` 为空、红线命中 0。

### 2.3 51 / 3 / 17 计数与 10 键复算

- **文件**：只读 `framework.txt`、`expected.txt`（0 行改动）。
- **职责**：用 `grep`/`awk` 独立复算节点、根、领域分布、层级子数、`depth` 集合与 10 键。
- **模板/键值**：`51/3/12/36/17·17·17`；`depth={1,2,3}`；`order∈{10,20,30,40}`；`expected.txt` 10 键。
- **命令**：`grep -c '^node=' …`；`grep -c 'parent=none' …`；`grep -c '^node=fw-io' …`（同 `fw-py`/`fw-ee`）；`awk` 按 `parent` 分组统计子数；`grep -o '^node=[^ ]*' … | sort | uniq -d`；`grep -o 'depth=[0-9]' … | sort -u`；逐键比对 `expected.txt`。
- **行数上限**：0 行改动。
- **验证**：上述命令原文 + `awk` 分组输出；10 键逐行对照。
- **判据**：`nodes=51`、`roots=3`、`io/py/ee=17/17/17`、二级 12、三级 36、每根子数 `[4,4,4]`、每二级子数 `[3×12]`、`depth={1,2,3}`、`dup=0`；`expected.txt` 10/10 键与复算一致（含 `framework_bytes`/`sha256`）。

## 4. 组 3 · 验收 / 回填（3 步）

依赖组 2；组判据：`FS-A-01…07`、`A-10…14` 全通过或如实登记，`A-08/09` 记「未验证」。

### 3.1 文件行数与字节验收

- **文件**：只读 `fixtures/framework/**`；3.3 统一写入 `report.md` 的 A-01 段。
- **职责**：按 `FS-E-01/02`、`FS-A-01` 记录「target / budget / actual / verdict」四列。
- **模板/键值**：文件数=3；单文件 `≤60/8,192`、`≤10/1,024`、`≤40/3,072`；合计 `≤200/12,288`。
- **行数上限**：0 行代码。
- **验证**：`find … -type f | wc -l`；`wc -l -c fixtures/framework/*`；`file …`；`shasum -a 256 …` 两次。
- **判据**：3 文件、实际 ≈97 行 / ≈7.6 KiB；任一超限即 verdict「未通过」并附实测与超限字节（`FS-E-02`）；指纹两次一致；不得改阈值或删行凑数。

### 3.2 投影 1:1 口径（T-18 对接）

- **文件**：只读数据与 `crates/sc-tools/src/tree/{types,query,plan}.rs` 对照；0 行代码。
- **职责**：核对 6 字段 1:1 映射与 `View` 元数据，复算三模式/计划口径；不改 `View`/`Node`/`tree_*`，不跑 `cargo`。
- **映射/键值**：`node→node_id`、`parent→parent_id`（`none`→`None`）、`title→title`、`depth→depth(u32)`、`order→order_key(i64)`、`path→Vec<String>`（按 `>` split）；`View{tree_version=1, nodes=51, links=[], edges=[]}`，`nodes` 按 `(depth, order_key, node_id)` 升序；`full=51`、`subtree(fw-io|fw-py|fw-ee)=17`、`path(fw-py-02-03)=3`、`truncated=false`；5 步计划 `depth=4`、`max_depth_after=4`、`create_root=false`、原 `View` 不变。
- **行数上限**：0 行代码。
- **验证**：`python3 -B -c` 内联投影复算（只读，输出 `projection=51/51`）；`git diff --stat crates/ Cargo.toml Cargo.lock`；`grep -rn 'fs_framework' crates/ | wc -l`。
- **判据**：51/51 六字段相等、无增删改名；`links=0`/`edges=0`/`version=1`；三模式与计划计数与手工复算一致；`FS-A-07` 静态通过；`FS-A-08/09` 记「未验证」（T-18 测试桩未接入，`D-19-05`），不得写「已验证」；`crates/`/`Cargo.*` 零 diff，`fs_framework` 命中 0。

### 3.3 `report.md` 与 `docs/todo.md` 第 74 行

- **文件**：新增 `docs/specs/framework_seed/report.md`；回填 `docs/todo.md` **第 74 行**（仅状态/进度列）。
- **职责**：报告按「结论 / 门禁 / 交付物与行数 / `FS-A-01…14` 逐项 / 偏差 / 验收口径 / 回滚 / 状态」八段；逐项标注「本机实测 / 仅静态断言 / 未验证」；偏差至少 `D-19-01`（rt07 实测 2 节点）、`D-19-02`（rt07 根 `depth=0`）、`D-19-03`（`|` 读取器声明与实现不符）、`D-19-04`（L6 `owner_task=T-09`）、`D-19-05`（A-08/09 未自动化）、`D-19-06`（`fw-*` 非 ULID）、`D-19-07`（`expected.txt` 6→10 键）。
- **模板/键值**：`todo.md:74` 仅两处可变——状态列、进度列。
- **行数上限**：`report.md` ≤120 行；`todo.md` 净改 1 行。
- **验证**：`grep -n '| T-19 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/framework_seed/report.md`；`git status --short`。
- **判据**：T-19 仍在第 **74** 行且 diff 仅该行；全部通过才可「已完成 100%」，任一未通过/未验证保持「进行中」并附实测；报告每个数字附命令原文；无允许清单外新增文件。

## 5. 验收命令清单（9 条 + 1 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `find fixtures/framework -type f \| sort` | 恰 3 文件（`.md/.txt`） |
| G-02 | `wc -l -c fixtures/framework/*` | 合计 ≤200 行 / ≤12,288 B |
| G-03 | `python3 -B - <<'PY' … PY`（design §2.5.2） | 首行 `passed `，含 `nodes=51 roots=3` 与 `io:17 py:17 ee:17` |
| G-04 | `grep -c`（`^node=` / `parent=none` / 三领域）+ `awk` 分组 | 51 / 3 / 17·17·17 / 12 / 36 |
| G-05 | `file`；`grep -c $'\r'`；`grep -c $'\t'`；末尾 `\n` | `UTF-8 text`；CR=0；TAB=0；有末尾换行 |
| G-06 | `shasum -a 256 fixtures/framework/*` ×2 | 两次一致且等于 `expected.txt` 的 `sha256` |
| G-07 | `git status --short`；`git diff --stat crates/ Cargo.toml Cargo.lock scripts/` | 仅 3 新增；diff 为空 |
| G-08 | `grep -cE '/Users/\|/home/\|https?://\|api_key\|apiKey\|createWorkBuddyCloud\|/\.cloud/llm/' fixtures/framework/*` | 0 |
| G-09 | `python3 -B scripts/check_repo_hygiene.py` | 退出 0；`passed=8 failed=0` |
| R-01 | `rm -rf fixtures/framework; rm -f docs/specs/framework_seed/report.md; git restore docs/todo.md` | `git status --short fixtures/` 空；第 74 行回「未开始 0%」 |

> 计数口径：验收 **9 条**（G-01…G-09）；回滚 **1 条**（R-01）。G-03 的 8 组篡改样本计入 2.1 判据，不另编号。
> G-09 若报出条目不在 `fixtures/framework` 内，只登记、不改他人文件、不关闭门禁（spec §7.4-3）；本任务命中须为 0。

## 6. 回滚

R-01：整目录删除 `fixtures/framework/`（恰 3 文件）→ 删 `report.md` → `git restore docs/todo.md`；`Cargo.*`/`scripts/**`/`crates/**` 零改，无反向迁移；`fixtures/tree/rt07` 从未被引用，不受影响。

## 待用户确认：无
