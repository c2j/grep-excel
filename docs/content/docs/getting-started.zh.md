---
title: 快速开始
description: 安装 grep-excel，并完成第一次搜索、表清单查询和 SQL 查询。
weight: 10
---

## 安装 {#install}

从 [GitHub Releases](https://github.com/c2j/grep-excel/releases) 下载对应平台的二进制文件。Linux 或 macOS 下解压并赋予执行权限：

```bash
chmod +x grep_excel
./grep_excel --help
```

Windows 下运行 `grep_excel.exe --help`。发行产物与平台相关；请查看具体发行页，不要假设一定存在 macOS 构建。

从源码构建：

```bash
git clone https://github.com/c2j/grep-excel.git
cd grep-excel

# 快速默认构建：Memory 引擎
cargo build --release -p grep-excel

# MCP、压缩包、分享链接、PDF、Parquet 与 XLSX 写入
cargo build --release -p grep-excel --features full
```

二进制文件输出到 `target/release/grep_excel`。

> [!IMPORTANT]
> `full` **不包含** DuckDB 或 SQLite。默认构建和 `full` 构建使用 Memory 引擎，它支持搜索与过滤，但不支持 SQL。执行 SQL 需要编译时启用 `engine-duckdb` 或 `engine-sqlite`。

## 第一次搜索 {#first-search}

传入一个或多个文件以及查询词：

```bash
grep_excel data.xlsx -q "关键词"
grep_excel data.xlsx -q "Engineering" -m exact
grep_excel data.xlsx -q "San%" -m wildcard
grep_excel data.xlsx -q "error|warning" -m regex
```

常用过滤条件：

```bash
grep_excel data.xlsx -q "关键词" -c "Name"
grep_excel data.xlsx -q "关键词" -s "Sheet1"
grep_excel data.xlsx -q "deleted" -v
```

不指定查询或其他动作标志时，grep-excel 会打开 TUI，并自动显示第一个工作表。

## 查看表 {#inspect-tables}

列出导入的文件、工作表、别名和列：

```bash
grep_excel data.xlsx employees.xlsx -t
```

每个工作表都有类似 `sheet_1_0` 的内部表名和类似 `data.Sheet1` 的友好别名。编写 SQL 时，请使用 `--list-tables` 显示的名称。

## 第一次 SQL 查询 {#first-sql}

SQL 需要支持 SQL 的引擎。例如，使用 DuckDB 构建后执行：

```bash
cargo build --release -p grep-excel --no-default-features \
  --features file-dialog,engine-duckdb,mcp-server,share-url,pdf-support

grep_excel data.xlsx -x "SELECT * FROM sheet_1_0 LIMIT 10"
grep_excel data.xlsx -x \
  "SELECT Department, COUNT(*) AS headcount FROM sheet_1_0 GROUP BY Department"
```

一次性搜索和 SQL 结果默认输出 Markdown。使用 `pretty` 可得到对齐的终端表格，使用 `--export` 可导出 CSV：

```bash
grep_excel data.xlsx -q "关键词" -f pretty
grep_excel data.xlsx -q "关键词" -e results.csv
```

`json` 和 `simple` 是合法取值，但当前一次性搜索和 SQL 仍按 Markdown 渲染。需要 JSON 或 TSV 风格的工具输出时请使用 `--exec`；详见[搜索与 SQL](../search-and-sql/#export-results)。

## 下一步 {#next-steps}

- 在[搜索与 SQL](../search-and-sql/)中学习匹配、过滤、SQL 与自动化。
- 在[格式与引擎](../formats-and-engines/)中选择正确的二进制特性。
- 在 [CLI 参考](../cli-reference/)中查阅全部参数。
