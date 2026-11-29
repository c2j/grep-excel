---
title: Search and SQL
description: Match rows with fulltext, exact, wildcard, or regex search, then filter, query, join, and automate with SQL.
weight: 20
---

## Search modes {#search-modes}

| Mode | Behavior | Example |
|------|----------|---------|
| `fulltext` | Case-insensitive substring in Memory; DuckDB and SQLite use unescaped `LIKE`/`ILIKE`, so `%` and `_` also act as wildcards | `-q "john"` matches `John Smith` and `Johnson` |
| `exact` | Case-sensitive, whole-cell match | `-q "Engineering" -m exact` |
| `wildcard` | Case-insensitive `%` / `_` patterns in Memory and SQLite; case-sensitive SQL `LIKE` in DuckDB | `-q "San%" -m wildcard`; `%` is any sequence, `_` is one character |
| `regex` | Case-insensitive Rust regular expression | `-q "error\|warning" -m regex` |

Combine a query with column, sheet, inversion, and aggregation filters:

```bash
grep_excel data.xlsx -q "ERROR" -c "Level" -s "Logs" -v
grep_excel data.xlsx -q "Engineering" -g "JobTitle"
```

`--aggregate` reports the frequency of each non-empty value in the selected column among matched rows. It does not return distinct cardinality; use SQL `COUNT(DISTINCT column)` for that.

## Table names {#table-names}

Use `--list-tables` before writing SQL:

```bash
grep_excel data.xlsx employees.xlsx -t
```

- Internal table names follow `sheet_{file_id}_{sheet_index}`, such as `sheet_1_0`.
- Friendly aliases follow `filename.sheetname`, such as `data.Sheet1`.
- Aliases are convenient for joins but must be quoted when they contain spaces or special characters.

## SQL queries {#sql-queries}

SQL runs only when the binary includes DuckDB or SQLite. The Memory engine rejects SQL execution.

```sql
SELECT * FROM sheet_1_0 LIMIT 10

SELECT Department, COUNT(*) AS headcount
FROM sheet_1_0
GROUP BY Department
ORDER BY headcount DESC

SELECT e.Name, e.Department, d.Manager
FROM employees.Sheet1 AS e
JOIN departments.Sheet1 AS d
  ON e.Department = d.Department
```

Omit semicolons in one-shot `--sql` and `execute_sql`. `materialize_query` strips all trailing semicolons before validation; embedded or non-trailing semicolons still fail. The interactive REPL accepts semicolons as statement terminators.

SQL validation is not a filesystem sandbox. DuckDB table functions such as `read_text()` can read files accessible to the process; review untrusted SQL and run with least-privilege filesystem or container permissions.

SQL support and functions depend on the selected engine. DuckDB-specific examples in older guides do not apply to SQLite or Memory builds.

## JSON tool pipelines {#exec-pipelines}

`--exec` invokes the same named tools directly without starting an MCP server. It accepts one JSON object or an array executed in order with shared session state:

```bash
grep_excel data.xlsx --exec \
  '{"tool":"search","params":{"query":"张三","mode":"exact"}}'

grep_excel --exec '[
  {"tool":"import_file","params":{"file_path":"data.xlsx"}},
  {"tool":"get_metadata","params":{}},
  {"tool":"search","params":{"query":"ERROR","limit":20}}
]'
```

Positional files are imported before the commands run. `--exec` defaults to JSON. Select another format with separate arguments such as `--format simple` or `-f simple`; the attached form `--format=simple` is not detected and still produces JSON. Its local `import_file` dispatcher accepts filesystem paths, not share URLs; use the MCP server or positional input for share URLs.

## Shell commands per row {#run-commands}

`--run` executes a command for each row matched by `--query` or `--sql`:

```bash
grep_excel data.xlsx -q "ERROR" -c "Level" \
  --run './analyzer ${Message}'
```

`${column_name}` values are already single-quote shell-escaped by grep-excel, so do not wrap the placeholder in another pair of quotes. `$$` emits a literal dollar sign. The command itself still runs through `sh -c`; only use trusted command templates and review what each placeholder expands to.

Write stdout into a new column and export the full workbook when XLSX writing is enabled:

```bash
grep_excel data.xlsx -q "TODO" -c "Type" \
  --run './classifier ${Title}' \
  --run-output-column "Category" \
  --export output.xlsx
```

> [!WARNING]
> SQL-selected rows do not retain file and sheet identifiers, so `--run-output-column` cannot reliably write back results selected with `--sql`. With multiple imported files, `--run --export` repeatedly writes to the same output path and the last workbook wins; export one file per output path or use separate invocations.

## Export results {#export-results}

```bash
grep_excel data.xlsx -q "keyword" -f markdown
grep_excel data.xlsx -q "keyword" -f pretty
grep_excel data.xlsx -q "keyword" -e results.csv
```

One-shot search and SQL currently render Markdown for every accepted format except `pretty`. Although `json` and `simple` are accepted values, they still render Markdown in this mode; `--exec` honors JSON and TSV-style output for supported tool results. `--export` writes search or SQL results to CSV, while MCP `export_query` writes an XLSX query result.
