---
title: Get started
description: Install grep-excel and run your first search, table listing, and SQL query.
weight: 10
---

## Install {#install}

Download a binary from [GitHub Releases](https://github.com/c2j/grep-excel/releases), extract it, and make it executable on Linux or macOS:

```bash
chmod +x grep_excel
./grep_excel --help
```

On Windows, run `grep_excel.exe --help`. Release artifacts are platform-specific; consult the release page rather than assuming a macOS build exists.

To build from source:

```bash
git clone https://github.com/c2j/grep-excel.git
cd grep-excel

# Fast default build: Memory engine
cargo build --release -p grep-excel

# MCP, archives, share URLs, PDF, Parquet, and XLSX writing
cargo build --release -p grep-excel --features full
```

The binary is written to `target/release/grep_excel`.

> [!IMPORTANT]
> `full` does **not** include DuckDB or SQLite. The default and `full` builds use the Memory engine, which supports search and filtering but not SQL. For SQL, compile with `engine-duckdb` or `engine-sqlite`.

## First search {#first-search}

Pass one or more files and a query:

```bash
grep_excel data.xlsx -q "keyword"
grep_excel data.xlsx -q "Engineering" -m exact
grep_excel data.xlsx -q "San%" -m wildcard
grep_excel data.xlsx -q "error|warning" -m regex
```

Useful filters:

```bash
grep_excel data.xlsx -q "keyword" -c "Name"
grep_excel data.xlsx -q "keyword" -s "Sheet1"
grep_excel data.xlsx -q "deleted" -v
```

Without a query or another action flag, grep-excel opens its TUI and displays the first sheet automatically.

## Inspect tables {#inspect-tables}

List imported files, worksheets, aliases, and columns:

```bash
grep_excel data.xlsx employees.xlsx -t
```

Each worksheet has an internal name such as `sheet_1_0` and a friendly alias such as `data.Sheet1`. Use the names shown by `--list-tables` in SQL.

## First SQL query {#first-sql}

SQL requires a SQL-capable engine. For example, build with DuckDB and run:

```bash
cargo build --release -p grep-excel --no-default-features \
  --features file-dialog,engine-duckdb,mcp-server,share-url,pdf-support

grep_excel data.xlsx -x "SELECT * FROM sheet_1_0 LIMIT 10"
grep_excel data.xlsx -x \
  "SELECT Department, COUNT(*) AS headcount FROM sheet_1_0 GROUP BY Department"
```

Normal one-shot search and SQL results default to Markdown. Use `pretty` for an aligned terminal table or `--export` for CSV:

```bash
grep_excel data.xlsx -q "keyword" -f pretty
grep_excel data.xlsx -q "keyword" -e results.csv
```

The `json` and `simple` values are accepted but currently still render Markdown in one-shot search and SQL. Use `--exec` when you need JSON or TSV-style tool output; see [Search and SQL](../search-and-sql/#export-results).

## Next steps {#next-steps}

- Learn matching, filtering, SQL, and automation in [Search and SQL](../search-and-sql/).
- Choose the right binary features in [Formats and engines](../formats-and-engines/).
- Look up every flag in the [CLI reference](../cli-reference/).
