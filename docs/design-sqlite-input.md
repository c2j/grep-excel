# SQLite 数据库文件读取 — 设计文档（c2j/grep-excel #58）

- 状态：已按本设计实现（单 PR 三段 commit：格式接入 → 解析器/测试 → 文档）。原「开放问题」已裁决，见 §11。
- 对应 issue：https://github.com/c2j/grep-excel/issues/58
- 日期：2026-12-25
- 范围：`.sqlite` / `.sqlite3` / `.db` / `.db3` 文件作为**只读表格输入源**进入现有 grep 与 `--sql` 管线。库内每张用户表/视图 → 一个 `SheetData`（sheet 名 = 表名）。

---

## 0. 现状（调查结论，均带代码定位）

- 格式枚举 12 变体，无 SQLite：`crates/core/src/format.rs:7-32`；扩展名分发 `from_path`：`format.rs:37-72`；`--as` 取值 `from_name`：`format.rs:75-91`；帮助名清单 `ALL_NAMES`：`format.rs:94-96`；归档过滤扩展名 `TABLE_EXTENSIONS`：`format.rs:100-103`。
- 未知扩展名兜底回退 Excel（calamine `open_workbook_auto` 失败后报错）：`crates/core/src/excel.rs:91`。传入 SQLite 文件现状即走到这条兜底。
- 解析总分发 `parse_file_as`：`excel.rs:81-106`；元数据分发 `parse_file_metadata`：`excel.rs:823-846`；流式逐 sheet `for_each_sheet`：`excel.rs:933-964`；修复路径 `parse_file_repair`：`excel.rs:1137-1148`、`for_each_sheet_repair`：`excel.rs:1152-1196`。SQLite 需要在前两处与两个修复路径各加一个 `Sqlite` 分支（见 §2/§3）。
- 单元格模型：`SheetData { name, headers: Vec<String>, rows: Vec<Vec<String>>, col_widths }`：`excel.rs:340-345`。全仓**没有 `Dom` 类型**（issue 调查记录中的「Dom」在代码中无对应物，grep 全仓无命中）；calamine 的 `Data` 也被 `data_to_string` 拍平为 String（`excel.rs:347-364`）。因此值映射的目标是 **String 单元格**（§4）。
- rusqlite 已在依赖树中且为 bundled：`crates/core/Cargo.toml:49-51`（`rusqlite = { version = "0.32", features = ["bundled", "functions"], optional = true }`），当前仅服务内部 SQL 引擎 `engine-sqlite`（`crates/core/src/engine/sqlite.rs`）。
- feature 接入先例：`pdf-support` / `parquet-support` 均为「真实实现函数 `#[cfg(feature = ...)]` + `#[cfg(not(feature = ...))]` 具名报错 stub」双体结构：`crates/core/src/parquet_table.rs:12-68`（实现）、`parquet_table.rs:100-106`（stub，报 `parquet_not_enabled`）；对应 i18n 双语具名错误：`crates/core/src/i18n.rs:1709-1737`。
- 魔数检测先例：`detect_by_magic`（读文件头判 ZIP）：`crates/core/src/archive.rs:119-136`，魔数常量 `archive.rs:30-31`。
- 引擎为编译期选择，`DefaultEngine` 优先级 DuckDB > SQLite > Memory：`crates/core/src/engine/mod.rs:390-409`；导入路径统一先 `parse_file` 物化再入引擎（如 `engine/sqlite.rs:32-35` 的 `import_csv`）。
- CLI 侧 `--as` 为粘性参数解析并经 `from_name` 校验、未识别时用 `ALL_NAMES` 提示：`crates/cli/src/main.rs:32-41`；导入经 `parse_file_as`：`main.rs:417-428`；sheet 别名命名 `{file_stem}.{sheet_name}`：`main.rs:931`。
- 文档面锚点：`README.md:149-165` 格式表（`README.md:15` 一句话简介）、`docs/UserGuide.md:77`（扩展名清单）、`:103`（示例）、`:209`（`--as` 取值）、`:896`（FAQ），均有 `.zh-CN.md` 对应版；CI 门禁三件套 `.github/workflows/ci.yml:24-31`；发布 features 矩阵 `.github/workflows/release.yml:23,29,35,207`。

---

## 1. 设计决策总表

| # | 决策点 | 结论（推荐） | 主要理由 | 未采纳备选 |
|---|---|---|---|---|
| 1 | feature 策略 | 新增 **optional feature `sqlite-input`**（默认关），bundled SQLite；复用 in-tree rusqlite 0.32（`core/Cargo.toml:51`），与 `engine-sqlite` 相互独立、可同时启用 | 默认构建（core 仅 `engine-memory`，`core/Cargo.toml:62`）与桌面构建不受影响；发布矩阵（win7 nightly + zigbuild，`release.yml:207`）无系统 libsqlite3 保障，bundled 是唯一稳妥选择 | 升默认依赖；系统 libsqlite3 |
| 2 | 格式接入 | `FileFormat::Sqlite` 变体；`from_path` 增 `.sqlite/.sqlite3/.db/.db3`；`from_name` 增 `sqlite`（canonical）+ `sqlite3/db/db3` 别名，`ALL_NAMES` 只加 `sqlite`；新增 16 字节 magic 头校验（`SQLite format 3\0`）作为具名报错依据 | 与「拒绝而非误译」契约一致：误标 `.db` 直接报「不是 SQLite 3 数据库」，不再落 Excel 兜底误译（`excel.rs:91`） | 对未知扩展名做魔数嗅探（违背 `from_path` 契约注释 `format.rs:35-36`） |
| 3 | 表遍历与物化 | 遍历 `sqlite_master`（type ∈ {table, view}，排除 `sqlite\_%`，注意 `_` 转义）；v1 **整表物化、逐表推进**（rusqlite 游标天然逐行，内存上界 = 最大单表）；`-t` 元数据路径只读 `sqlite_master` + `COUNT(*)`，不取行 | 与现有所有解析器一致（DBF 整读 `excel.rs:242`；PDF/Parquet 同物化）；懒加载已另有引擎级方案（`docs/plans/2026-07-16-large-file-lazy-loading.md`） | OFFSET/LIMIT 分页懒加载（复杂度高、无解析器先例） |
| 4 | 类型与值映射 | `NULL→""`；`INTEGER→i64 十进制`；`REAL→f64 Display`；`TEXT→UTF-8 原文`（非法 UTF-8 → 具名报错）；`BLOB→小写 hex（`0x` 前缀）`；布尔（INTEGER 0/1）不做 TRUE/FALSE 翻译 | NULL→空串与 dbf（`excel.rs:283-293` `unwrap_or_default`）、csv（原生字符串）、parquet（`parquet_table.rs:49-51`）一致；REAL 走 Rust `f64::to_string` 与 Excel 路径（`excel.rs:352`）天然一致 | NULL 占位标记；BLOB 跳过/占位（丢信息、不可 grep） |
| 5 | 错误语义 | **9 个 i18n 双语具名错误函数**（§5 表），`anyhow::bail!` 抛出；rusqlite `sqlite_error_code()` 映射 BUSY/LOCKED→`sqlite_locked`、NotADatabase→`sqlite_not_sqlite`、其余→`sqlite_corrupt`；零用户表/视图→`sqlite_empty_db` | 本仓 `src` 无 thiserror 用法（grep 证实），具名错误 = i18n 具名函数，沿用 `pdf_not_enabled`（`i18n.rs:1709`）等先例 | 新建 thiserror 错误枚举 |
| 6 | CLI 与文档面 | `--as sqlite` 覆盖自动识别（既有粘性参数机制自动生效，`main.rs:32-41`）；README×2 / UserGuide×2 / DeveloperGuide×2 格式表与清单更新；`full` feature 纳入 `sqlite-input` 使 clippy 门禁覆盖新代码；`release.yml`/`ci.yml` features 同步 | clippy 只跑 `-p grep-excel --features full`（`ci.yml:25-26`），不进 `full` 则新代码永不被 lint | — |
| 7 | 测试计划 | fixture **运行时用 rusqlite 生成**（tempfile dev-dep 已有 `core/Cargo.toml:58-59`），不提交二进制；12 用例清单见 §7；门禁沿用 fmt / clippy `-D warnings` / core+cli 全量 | issue 验收标准明确禁止二进制 fixture；运行时生成可覆盖坏库/加锁等动态场景 | 提交 .sqlite 二进制 fixture |
| 8 | 实现切分 | 3 个 PR：① 格式接入 + feature 未启用错误；② 解析器 + 错误语义 + 测试；③ 文档 + release/CI。预估 0.5d / 1d / 0.5d | 评审粒度清晰；①② 可独立红→绿（TDD） | 单 PR（面大，review 困难） |

---

## 2. §1 feature 策略

**决策**：新增 optional feature `sqlite-input`，默认关；rusqlite 走 `bundled`；复用既有依赖条目 `core/Cargo.toml:51`（`dep:rusqlite`），feature 定义 `sqlite-input = ["dep:rusqlite"]`。

**理由**：

1. **默认面不受影响**。core 默认 features 只有 `engine-memory`（`core/Cargo.toml:62`）；CLI 默认 `engine-memory + file-dialog`（`crates/cli/Cargo.toml:50`）。bundled SQLite 是 C amalgamation 编译（约数十秒级），虽远轻于 DuckDB/PDF 工具链，但默认构建「快」是该仓明示的工程取向（AGENTS.md「Build / test gotchas」）。
2. **发布矩阵决定必须 bundled**。release.yml 用 `cargo zigbuild --target *.2.31`（glibc 2.31）与 nightly `-Zbuild-std --target x86_64-win7-windows-msvc`（`release.yml:107,207`）——系统 libsqlite3 在 win7 / 交叉编译下无版本与可用性保障。既有 `engine-sqlite` 已是 bundled（`core/Cargo.toml:51`），沿用即可，无新增构建系统面。
3. **与 `engine-sqlite` 正交**。`sqlite-input` 是输入解析（物化成 `SheetData` 后走统一导入管线，任何编译期引擎均可消费）；`engine-sqlite` 是 SQL 引擎实现。两者独立声明、Cargo 特征归一后共享同一 rusqlite 构建。不开 `engine-sqlite` 也能读 .db；反之 `engine-sqlite` 用户加开 `sqlite-input` 几乎零增量编译。
4. **命名**：`sqlite-input` 而非 `sqlite-support`——后者与 `engine-sqlite` 形似易混；`-input` 后缀明示「输入格式」语义。

**未采纳**：升默认依赖（违背默认构建轻量取向）；`sqlite-input` 依赖 `engine-sqlite`（制造假耦合）；系统 libsqlite3（见理由 2）。

**接线清单（实现 PR ①）**：
- `crates/core/Cargo.toml:61-73` `[features]` 加 `sqlite-input = ["dep:rusqlite"]`
- `crates/cli/Cargo.toml:49-63` 加 `sqlite-input = ["grep-excel-core/sqlite-input"]`，并加入 `full`（`cli/Cargo.toml:63`）
- `crates/core/src/lib.rs` 加 `pub mod sqlite_table;`（无条件注册，函数体 feature 双体，见 §2 of 决策 2）

---

## 3. §2 格式接入

**决策**：

1. **枚举变体**：`FileFormat::Sqlite`（`format.rs:7-32` 加第 13 个变体，doc 注释注明「SQLite database files: .sqlite .sqlite3 .db .db3 — tables/views read-only」）。
2. **`from_path`**（`format.rs:37-72`）：`ext.eq_ignore_ascii_case("sqlite" | "sqlite3" | "db" | "db3") → Some(Self::Sqlite)`。
   - `.db` 风险已知：Berkeley DB 等也用 `.db`。**这正是 magic 校验的用武之地**：内容头不匹配 → 具名报错 `sqlite_not_sqlite`（§5），拒绝而非落 Excel 兜底误译（现状 `excel.rs:91`）。
3. **`from_name`**（`format.rs:75-91`）：`"sqlite" | "sqlite3" | "db" | "db3" => Some(Self::Sqlite)`；`ALL_NAMES`（`format.rs:94-96`）只加 canonical `"sqlite"`（先例：`from_name` 接受 `xlsx`/`xls` 别名但 `ALL_NAMES` 只列 `"excel"`，`format.rs:88,94`）。`--as` 未识别警告（`main.rs:39-41`）自动随 `ALL_NAMES` 更新，无需改 CLI。
4. **`TABLE_EXTENSIONS`**（`format.rs:100-103`）：四个扩展名全加——归档过滤（`archive.rs:19` 直接转发该常量）与 CLI 面保持一致。
5. **magic byte 校验**：新增 `fn is_sqlite_file(path) -> bool`（放 `sqlite_table.rs`，读前 16 字节比对 `b"SQLite format 3\x00"`），复刻 `detect_by_magic` 的打开失败→返回 None/false 容错风格（`archive.rs:119-136`）。**只用于报错定性**，不用于正向嗅探：
   - 扩展名归属 SQLite 分支后，打开连接前先验头；失配 → `sqlite_not_sqlite` 具名错误（覆盖：误标 `.db`、SQLCipher 加密库、纯垃圾文件）。
   - 不改变 `from_path` 对未知扩展名返回 `None` 的契约（`format.rs:35-36` 注释），不做全局嗅探。
6. **分发接线**：
   - `parse_file_as`（`excel.rs:93-105`）：`FileFormat::Sqlite => parse_sqlite(path)`
   - `parse_file_metadata`（`excel.rs:835-842`）：并入 `metadata_from_full_parse` 组（见 §3 的轻量元数据例外说明——该组走全量解析，SQLite 用 §3 的 COUNT 版本替代，实现为在 `metadata_from_full_parse` 前单独分支）
   - `parse_file_repair`（`excel.rs:1141-1147`）：与 Pdf/Parquet 同待遇，路由正常解析（`excel.rs:1145-1146` 先例）
   - `for_each_sheet_repair`（`excel.rs:1155-1167`）：并入 Csv/Dbf/… 组臂
   - `for_each_sheet`（`excel.rs:949-963`）：`_ =>` 兜底臂经 `parse_file` 已覆盖，无需显式分支（保持最小改动）
7. **feature 关闭行为**：`parse_sqlite` 采用 parquet 同款双体（`parquet_table.rs:12 / 100-106`）：stub 报 `sqlite_not_enabled()`。即 feature 关闭时 `.db` 文件得到「重编译启用」的具名指引，而非现状的 Excel 兜底报错——这是行为修正，正是本 issue 的动机之一。

---

## 4. §3 表遍历与物化

**决策**：

1. **遍历范围**：
   ```sql
   SELECT name, type FROM sqlite_master
   WHERE type IN ('table','view') AND name NOT LIKE 'sqlite\_%' ESCAPE '\'
   ```
   含**视图**（issue 验收标准要求视图可检索）；排除 `sqlite_%` 内部表（`sqlite_sequence`、`sqlite_stat1` 等）。**注意 issue 原文 `NOT LIKE 'sqlite_%'` 有缺陷**：`_` 在 LIKE 中是单字符通配符，会误杀 `sqliteX…` 命名的用户表；必须 `ESCAPE '\'` 转义。保持 `sqlite_master` 自然序（建表序）输出——与「文件自身顺序」惯例一致（Excel 按 workbook 顺序、归档按条目顺序），固定 fixture 下天然确定，测试无需额外排序。
2. **列来源**：`PRAGMA table_info("<name>")`（标识符双引号包裹、内部 `"` 翻倍转义），取 `name` 列为 headers；`SELECT * FROM "<name>"` 的列序与 `table_info` 序一致，行数据按索引对齐。
3. **行读取与内存上界**：v1 **整表物化**——`SELECT *` + rusqlite 语句游标逐行 `next()`，行进 `Vec`，表完成即得一个 `SheetData`。内存上界 = **最大单表**（`for_each_sheet` 的 handler 消费语义使 sheet 可被引擎逐个收走，`excel.rs:949-963`）。这与仓内所有解析器同构（DBF `reader.read()` 整读 `excel.rs:242`；PDF/Parquet 物化全表；无任何解析器做行数上限或分页）。
   - **不设行数上限**（与全仓一致；上限 flag 留作后续）。
   - **不设 busy_timeout**：默认 0，加锁立即失败 → `sqlite_locked` 具名报错，CLI 行为确定（拒绝而非挂起等待）。
   - **打开方式**：`Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)`——不建 `-wal`/`-shm` 之外的副作用、绝不写用户库；WAL 模式库需可读 `-wal`/`-shm`，不可用时归入 `sqlite_open_failed` 报错并附 rusqlite 源错误。
4. **`-t`/元数据路径的内存优化**：`parse_file_metadata` 的 SQLite 分支**不走全量解析**：读 `sqlite_master` 得表/视图名，再对每个对象执行 `SELECT COUNT(*)`，headers 用 `PRAGMA table_info`，`row_count` 用 COUNT 结果。大库 `-t` 秒回（对照 large-file-lazy-loading 计划对 HTML/Text 元数据浪费的同类修正，`docs/plans/2026-07-16-large-file-lazy-loading.md` Phase 1）。
5. **空对象语义**：
   - 库中**零用户表/视图** → 具名报错 `sqlite_empty_db`（issue 验收要求）。
   - 存在对象但某表 **0 行** → 物化为 headers-only sheet（`--sql` 仍可查其 schema；grep 结果为空是真实语义）。与 Parquet「无数据行即 bail」（`parquet_table.rs:53-55`）不同：Parquet 单文件单对象，bail 合理；SQLite 一库多对象，单对象空不该殃及全库。**开放问题 OQ-3** 备选：全库所有对象均 0 行时是否升级为 `sqlite_no_data` 报错。
   - **0 列表**（`CREATE TABLE t();` 在 SQLite 合法）→ 跳过该对象；若跳过后再无对象 → `sqlite_empty_db`。

**未采纳**：OFFSET/LIMIT 分页（无先例、复杂度）；`ATTACH DATABASE` 只读直挂引擎（引擎级快路径，见「非目标」）；行数上限。

---

## 5. §4 类型与值映射

**映射目标勘误**：任务书所写「本仓 `Dom`」在代码中不存在；实际模型是 `SheetData.rows: Vec<Vec<String>>`（`excel.rs:340-345`），calamine `Data` 已被 `data_to_string` 拍平为 String（`excel.rs:347-364`）。SQLite 侧用 `Row::get_ref(idx)` 取 `ValueRef`，恰为本节五存储类：

| SQLite 存储类（ValueRef） | String 单元格 | 依据/一致性 |
|---|---|---|
| `NULL` | `""` 空串 | 与 dbf `unwrap_or_default`（`excel.rs:283-293`）、csv 原生空字段、parquet `unwrap_or_default`（`parquet_table.rs:49-51`）一致 |
| `INTEGER(i64)` | `i.to_string()` 十进制 | 布尔即 INTEGER 0/1，**不译 TRUE/FALSE**（SQLite 无布尔存储类，保持字面；DBF 的 TRUE/FALSE 是 dBase 格式语义，`excel.rs:298-306`，不外推） |
| `REAL(f64)` | `f.to_string()`（Rust Display） | 与 Excel 路径 `Data::Float(f) => f.to_string()`（`excel.rs:352`）完全一致（Rust Display：`2.0→"2"`、无科学计数法），无需 DBF 的整型化特判（`excel.rs:286-291`） |
| `TEXT(&[u8])` | UTF-8 原文 | `std::str::from_utf8` 失败 → 具名报错 `sqlite_invalid_utf8(table, column, row)`（§5）。**不做 lossy**：文本格式的 lossy 回退（`excel.rs:8-16`）发生在有编码探测语境的整文件读取；数据库单值损坏字节应定位到单元格报错，拒绝而非误译 |
| `BLOB(&[u8])` | 小写 hex，`0x` 前缀（空 blob → `""`） | 可 grep（hex 可检索是真实能力）、自明其为二进制；parquet 对 Bytes 的 best-effort debug 串（`parquet_table.rs:89`）不可检索，不沿用。大 blob 内存 2× 膨胀风险见 OQ-1 |

**TEXT 编码**：SQLite TEXT 定义上为 UTF-8；非 UTF-8 字节序列意味着写入方越权使用，报 `sqlite_invalid_utf8`（消息含库内定位 + 建议用 sqlite3 CLI 导出）。

**边界**：
- 表/视图名含引号/空格/点：SQL 拼接一律 `"…"` 包裹 + `"` 翻倍（PRAGMA 与 SELECT 两处）。
- **重复列名**（SQLite 允许 `CREATE TABLE t(a,a)`）与**表达式视图列名**：v1 原样保留 headers，不重命名不去重（与 calamine 路径行为对齐）；`--sql` 侧对重复列名的处理是全格式共有的既有课题，不在本 PR 扩界。
- TEXT 内嵌 NUL：保留（Rust String 可容纳）；TUI 显示截断为既有显示层课题，不在本 PR 扩界（文档注明）。
- **日期/时间**：SQLite 无日期存储类，应用层惯例存 TEXT/REAL/INTEGER；v1 **不做** Excel 序列日期启发式（`excel.rs:553-743` 那套是 calamine 语义，不外推）。

---

## 6. §5 错误语义（具名错误变体草案）

本仓「具名错误」= `i18n.rs` 双语具名函数 + `anyhow::bail!`（src 中无 thiserror 用法；先例 `pdf_not_enabled` `i18n.rs:1709-1715`、`parquet_not_enabled` `i18n.rs:1726-1731`）。草案 9 变体（均入 `i18n.rs`，中英双语）：

| i18n 函数（草案签名） | 触发条件 | 中文文案草案 | rusqlite 映射 |
|---|---|---|---|
| `sqlite_not_enabled()` | feature 关闭时命中 Sqlite 分支 | 「SQLite 输入支持未启用。请使用 --features sqlite-input 重新编译以启用 .sqlite/.db 文件读取。」 | —（stub） |
| `sqlite_not_sqlite(path)` | magic 16 字节失配（预检）；兜底 `ErrorCode::NotADatabase` | 「文件 '{path}' 不是 SQLite 3 数据库（文件头 16 字节不匹配 'SQLite format 3'）。可能是误标扩展名的其他格式或加密数据库。」 | `ErrorCode::NotADatabase` |
| `sqlite_open_failed(path, err)` | 打开连接失败（缺文件、权限、WAL 副文件不可读） | 「无法打开 SQLite 数据库 '{path}': {err}」 | open 路径任意 Err |
| `sqlite_locked(path)` | 库被占用/加锁 | 「SQLite 数据库 '{path}' 被占用（锁）。请关闭占用它的程序后重试。」 | `ErrorCode::DatabaseBusy` / `DatabaseLocked`（经 `err.sqlite_error_code()`） |
| `sqlite_corrupt(path, detail)` | 遍历/查询中途失败（损坏、页校验失败） | 「SQLite 数据库 '{path}' 读取失败（可能已损坏）: {detail}」 | 其余 `SqliteFailure` 及遍历中 Err |
| `sqlite_empty_db(path)` | 零用户表/视图（或全部为 0 列表被跳过） | 「SQLite 数据库 '{path}' 不包含任何用户表或视图。」 | — |
| `sqlite_invalid_utf8(table, column, row)` | TEXT 值非法 UTF-8 | 「表 '{table}' 列 '{column}' 第 {row} 行的 TEXT 值不是合法 UTF-8，已拒绝解析。请用 sqlite3 CLI 导出后排查。」 | `from_utf8` Err |
| `sqlite_repair_not_supported()` | **未落地（§11 裁决 R5）**：CLI 无显式 repair 意图检查点，`parse_file_repair` 与 `for_each_sheet_repair` 均路由正常解析（pdf/parquet 同待遇），无调用点则不新增死代码 | — | — |
| `sqlite_virtual_table(name)` | **未落地（§11 裁决 R2）**：shadow 表静默跳过（避免逐表告警噪声），虚拟表本身照常导入 | — | — |

原则：**拒绝而非误译**——每个失败模式都有具名可行动的出口；不吞错、不静默替换值。锁定库不等待（busy_timeout 保持 0）。

---

## 7. §6 CLI 与文档面

**CLI 面**：
- `--as sqlite`（及 `sqlite3/db/db3` 别名）自动生效：`main.rs:32-41` 的粘性解析经 `from_name` 分发，未识别警告清单自动随 `ALL_NAMES`（`format.rs:94-96`）更新，CLI 代码改动为 **0 行**。
- 自动识别与 `--as` 的关系：默认按扩展名（`from_path`）；`--as` 覆盖误标扩展名；`--as sqlite` 强制解析时若内容非 SQLite → `sqlite_not_sqlite`（拒绝）。
- 导入路径（`main.rs:417-428`）、TUI/MCP 元数据（`parse_file_metadata`）零改动自动获得新格式；MCP 无需新增工具或参数（`types.rs` 不动）。
- sheet 别名沿用 `{file_stem}.{sheet_name}`（`main.rs:931`）；表名含点可能产生歧义别名，既有局限，文档注明即可。

**文档更新清单（实现 PR ③）**：
- `README.md:15`（一句话格式清单加 SQLite）+ `README.md:149-165` 格式表加一行：`| SQLite database | `.sqlite` `.sqlite3` `.db` `.db3` | ❌ read-only |`
- `README.zh-CN.md` 对应表（dBase 行 `:161` 邻域）同加
- `docs/UserGuide.md:77` 扩展名清单、`:103` 示例（如 `grep_excel legacy.db -q "Smith"`）、`:209` `--as` 取值清单、`:896` FAQ 扩展名问答 + `.zh-CN.md` 对应处
- `docs/DeveloperGuide.md` 解析模块清单（与 `parquet_table`/`pdf_table` 并列处）加 `sqlite_table.rs` + `.zh-CN.md`
- `.github/workflows/release.yml:23,29,35,207` features 追加 `sqlite-input`
- `.github/workflows/ci.yml:27-29` core 测试 feature 集追加 `sqlite-input`
- clippy 门禁覆盖：`sqlite-input` 进 CLI `full`（`cli/Cargo.toml:63`）后，`cargo clippy -p grep-excel --features full`（`ci.yml:25-26`）自然覆盖新代码，门禁命令本身不变

---

## 8. §7 测试计划

**fixture 策略**：运行时生成，不提交二进制。集成测试 `crates/core/tests/sqlite_input.rs`（feature 门控 `#![cfg(feature = "sqlite-input")]`），helper 用 rusqlite + tempfile（dev-dep 已有 `core/Cargo.toml:58-59`，参照 `workspace_fixture()` 的路径惯例用 `CARGO_MANIFEST_DIR`）：

```rust
fn write_db(path: &Path, stmts: &[&str]) // 逐条 execute，建完即关连接
fn corrupt_db(path: &Path)              // 写入 16 字节合法 magic + 随机垃圾 → NotADatabase
```

**用例清单（实现落地 16 例集成 + 2 例 feature-off stub，另有 format.rs 单测；每例先红后绿，TDD；测试名按 AGENTS.md 行为命名）**：

| # | 用例（建议测试名） | 锁定行为 |
|---|---|---|
| 1 | `sqlite_single_table_imports` | 单表 → 1 个 SheetData，表名即 sheet 名，headers 来自 table_info |
| 2 | `sqlite_multi_table_order_follows_master` | 多表按建表序输出 |
| 3 | `sqlite_view_is_searchable` | 视图进 SheetData 且行正确 |
| 4 | `sqlite_internal_tables_excluded` | `sqlite_sequence` 等不出现；`sqliteX` 命名的用户表**不**被误杀（ESCAPE 回归） |
| 5 | `sqlite_null_maps_to_empty_string` | NULL → ""（对照 dbf/csv 惯例） |
| 6 | `sqlite_blob_maps_to_hex` | BLOB → `0x…` 小写 hex；空 blob → "" |
| 7 | `sqlite_chinese_text_roundtrip` | 中文 TEXT 原样 |
| 8 | `sqlite_real_display_matches_excel_path` | REAL 2.0 → "2"（与 `excel.rs:352` 一致） |
| 9 | `sqlite_empty_db_named_error` | 零表 → `sqlite_empty_db` 文案断言 |
| 10 | `sqlite_corrupt_db_named_error` | 坏库（magic+垃圾）→ `sqlite_not_sqlite` / `sqlite_corrupt` |
| 11 | `sqlite_mislabeled_extension_rejected` | 内容非 SQLite 的 `.db` → `sqlite_not_sqlite`（拒绝而非 Excel 兜底）；`--as sqlite` 强制解析同样拒绝 |
| 12 | `sqlite_locked_db_named_error` | 同进程第二连接 `BEGIN EXCLUSIVE` 占库 → `sqlite_locked`（Windows 文件锁语义差异：`#[cfg(unix)]` 门控，避免 CI 抖动） |
| 13 | `sqlite_invalid_utf8_named_error` | `CAST(x'ff' AS TEXT)` 造非法 UTF-8 → 定位列报错 |
| 14 | `sqlite_metadata_uses_count_no_rows` | `-t`/元数据路径 row_count 正确且不物化行（单测层面以返回结构断言） |
| 15 | `sqlite_feature_off_stub_errors`（`#[cfg(not(feature = "sqlite-input"))]` 于独立文件） | stub → `sqlite_not_enabled` 文案 |
| 16 | `from_name/from_path/ALL_NAMES/TABLE_EXTENSIONS` 单测 | 并入 `format.rs` 现有 `#[cfg(test)]`（`format.rs:106-182` 同款） |

**门禁**（AGENTS.md/ci.yml 三件套逐条）：
```bash
cargo fmt --all -- --check
cargo clippy -p grep-excel --features full -- -D warnings
cargo test -p grep-excel-core --features pdf-support,parquet-support,archive-support,sqlite-input
cargo test -p grep-excel --features full
```

---

## 9. §8 实现切分与工作量

| PR | 内容 | 预估 | 独立验收 |
|---|---|---|---|
| ① `feat(input): FileFormat::Sqlite + sqlite-input feature` | 枚举变体、`from_path`/`from_name`/`ALL_NAMES`/`TABLE_EXTENSIONS`、`sqlite_table.rs` 骨架 + not-enabled stub、`is_sqlite_file` magic 助手、i18n `sqlite_not_enabled`、两端 Cargo.toml 接线、format 单测 | 0.5d | feature 关：`.db` 报具名「未启用」；开：文件头校验报 `sqlite_not_sqlite` |
| ② `feat(input): sqlite table/view parser with named errors` | `parse_sqlite` 实现（遍历/table_info/值映射/物化）、8 项错误语义接线、`parse_file_metadata` 轻量 COUNT 分支、repair/for_each 分发臂、`tests/sqlite_input.rs` 16 用例 | 1d | 用例 1-14 红→绿 |
| ③ `docs: sqlite input format surface` | README×2 / UserGuide×2 / DeveloperGuide×2 / release.yml / ci.yml | 0.5d | 文档锚点逐项过 |

合计 **≈2d**（issue 预估 S「实现面 <1d」只覆盖 happy path；错误面 + i18n 双语 + 16 用例 + 4 处分发接线是主要增量）。实现落地为**单 PR、三段逻辑 commit**（① 格式接入 → ② 解析器/错误/测试 → ③ 文档/CI/release），与任务书切分一致。

---

## 10. 非目标（v1 明确不做）

- **写回/另存 `.sqlite`**：SQLite 仅输入源（README 格式表「❌ read-only」）。
- **引擎级 ATTACH 直读快路径**：`engine-duckdb` 对 parquet 有原生直读先例（`parquet_table.rs:4-8` 注释）；SQLite 引擎编译时 `ATTACH` 源库可免二次物化，留作后续优化（语义差异：read-only attach 与 temp table 写入共存需验证）。
- **懒加载/虚拟视图集成**：见 `docs/plans/2026-07-16-large-file-lazy-loading.md`（引擎级 register_virtual），解析层不重复建设。
- **SQLCipher/加密库**：magic 校验直接按「非 SQLite 3 数据库」拒绝，不做解密支持。
- **日期序列启发式**、**FTS 全文语义特判**（见 OQ-2）、**行数上限 flag**。

## 11. 设计裁决（实现时已定，原「开放问题」）

| # | 问题 | 裁决 | 一句话理由 |
|---|---|---|---|
| R1 | BLOB hex 截断 | **v1 不截断，全量 hex** | 诚实且可 grep；截断标记留作真实场景需要时的后续增强 |
| R2 | FTS/虚拟表 shadow tables | **跳过 `{vtab}_` 前缀 shadow 表；虚拟表本身照常导入（可 SELECT）** | shadow 表是索引/压缩数据无检索价值，虚拟表内容（如 FTS 文档行）对用户有用；静默跳过不逐表告警 |
| R3 | 全库 0 行 | **不报错，返回 headers-only sheets**（仅零用户表/视图报 `sqlite_empty_db`） | 空结果对 grep 是真实语义，`--sql` 仍可查 schema；Parquet 的「无数据即 bail」只适用于单文件单对象 |
| R4 | 非法 UTF-8 TEXT | **fail-fast，整文件拒绝**，错误定位到表/列/行 | 「拒绝而非误译」契约；数据库单值损坏字节应显式暴露而非 lossy 吞掉 |
| R5 | `sqlite_repair_not_supported` / `sqlite_virtual_table` 错误变体 | **不落地** | 两个变体均无调用点（repair 路由正常解析；shadow 表静默跳过），不新增死代码 |
