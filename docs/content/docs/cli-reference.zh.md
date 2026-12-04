---
title: CLI 参考
description: 当前 grep-excel 工作区的完整命令行参数与分发行为。
weight: 70
---

## 用法 {#usage}

```text
grep_excel [FILES...] [OPTIONS]
```

不指定动作标志时启动 TUI。动作分发优先级为：`--exec` → `--run` → `--mcp` → `--list-tables` → `--interactive` → `--sql` → `--query` → TUI。

一次性 `--sql` 接受一条不带结尾分号的语句。交互式 REPL 使用分号作为语句结束符。

## 参数 {#options}

| 参数 | 说明 |
|------|------|
| `-i`、`--interactive` | 启动多行 SQL REPL |
| `--no-history` | 当前会话禁用持久化 REPL 历史 |
| `-q`、`--query <QUERY>` | 搜索词 |
| `-c`、`--column <COLUMN>` | 限定搜索列 |
| `-s`、`--sheet <SHEET>` | 限定搜索工作表 |
| `-m`、`--mode <MODE>` | `fulltext`（默认）、`exact`、`wildcard` 或 `regex` |
| `-v`、`--invert` | 返回不匹配的行 |
| `-e`、`--export <PATH>` | 将搜索或 SQL 结果导出为 CSV；在 `--run` 模式下，启用写入时导出一个完整工作簿 |
| `-x`、`--sql <QUERY>` | 执行一条不带分号的只读 SQL 语句；接受的前缀与语法取决于引擎 |
| `-t`、`--list-tables` | 列出导入表、别名和列 |
| `-f`、`--format <FORMAT>` | 接受 `markdown`（默认）、`pretty`、`json` 或 `simple`；各模式行为见下文 |
| `-g`、`--aggregate <COL>` | 输出匹配行中某列每个非空值的出现频次 |
| `-E`、`--exec <JSON>` | 执行一个 MCP 工具对象或工具对象数组 |
| `-X`、`--run <CMD>` | 对每个匹配行执行 shell 命令 |
| `--run-output-column <COL>` | 将命令标准输出存入新列或已有列，适用于 `--query` 行；SQL 行缺少写回标识 |
| `--mcp` | 通过 stdio 启动 MCP 服务 |
| `-r`、`--repair` | 导入前尝试修复损坏的 XLSX 文件 |
| `--kdocs-cookie <COOKIE>` | 金山文档分享下载 Cookie；需要 `share-url` |
| `--share-hosts <HOSTS>` | 逗号分隔的企业分享域名 |
| `--as <FORMAT>` | 对后续位置参数持续生效的解析器覆盖 |
| `-h`、`--help` | 显示帮助 |
| `-V`、`--version` | 显示版本 |

`--as` 在 Clap 之前解析，因此不出现在自动生成的参数列表中。它持续生效到下一个 `--as`；未覆盖的文件按扩展名检测。Clap 前扫描器会把布尔参数 `-r` / `--repair` 当作需要取值，并会把任意 `--option=value` 形式当作还要消耗下一个非选项参数。两种情况都可能吞掉位置文件并丢失其粘性 `--as` 覆盖。请把布尔参数放在 `--as` 前，长选项使用独立参数形式，并让文件紧跟在 `--as` 的值之后，例如 `grep_excel -r --as csv access.log`。

## 搜索模式 {#search-modes}

| 模式 | 匹配规则 |
|------|----------|
| `fulltext` | Memory 中为字面子串匹配；DuckDB 与 SQLite 中使用未转义的 `LIKE`/`ILIKE`，其中 `%` 和 `_` 为通配符 |
| `exact` | 区分大小写的整单元格相等 |
| `wildcard` | Memory 与 SQLite 中为不区分大小写的 `%` / `_` 模式；DuckDB 中为区分大小写的 `%` / `_` 模式 |
| `regex` | 不区分大小写的 Rust 正则 |

## 输出格式 {#output-formats}

| 格式 | 一次性搜索与 SQL | `--exec` |
|------|------------------|----------|
| `markdown` | Markdown 表格；默认 | 对支持的表格工具输出 Markdown |
| `pretty` | 对齐的人类可读终端表格 | 对支持的表格工具输出 Markdown 表格 |
| `json` | 合法取值，但当前仍按 Markdown 渲染 | 结构化 JSON；未用独立的 `--format <FORMAT>` 或 `-f <FORMAT>` 指定时的默认值 |
| `simple` | 合法取值，但当前仍按 Markdown 渲染 | 对支持的表格工具输出 TSV 风格结果 |

`--exec` 只识别独立的格式参数。`--format=simple` 等附加形式不会被识别，输出仍保持 JSON。

## 示例 {#examples}

```bash
grep_excel data.xlsx -q "关键词"
grep_excel a.xlsx b.xlsx -c "Name" -m exact
grep_excel awr_report.html -x "SELECT * FROM \"CPU Load\" LIMIT 20"
grep_excel sales.zip -q "Refund" -g "Department"
grep_excel data.xlsx -q "ERROR" --run './analyzer ${Message}'
grep_excel data.xlsx employees.xlsx -i
grep_excel --mcp
grep_excel --exec help
```

`${Message}` 等占位符已经过 shell 转义，不要再额外添加引号。导入多个文件时，`--run --export` 会把每个工作簿写入同一路径，因此每个输出路径只能使用一个文件。SQL 选中的行无法可靠使用 `--run-output-column`；详见[搜索与 SQL](../search-and-sql/#run-commands)。

## 依赖特性的参数 {#feature-flags}

- `--mcp` 需要 `mcp-server`；`export_query`、`save` 和 `save_as` 等 XLSX 写入工具也需要该特性。
- `--exec` 本身可在默认构建中运行读取和搜索工具；SQL 工具仍需要支持 SQL 的引擎。其 `import_file` 分发器只接受本地路径，不接受分享链接。
- 压缩包输入需要 `archive-support`。
- PDF 与 Parquet 输入分别需要 `pdf-support` 和 `parquet-support`。
- 分享链接需要 `share-url`。
- SQL 需要 `engine-duckdb` 或 `engine-sqlite`；仅 Memory 的二进制不能运行 `--sql`、SQL REPL 查询或 SQL 工具。

请针对实际分发的二进制运行 `grep_excel --help`；其编译特性决定可用行为。
