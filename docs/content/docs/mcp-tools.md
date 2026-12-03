---
title: MCP tool reference
description: All 19 grep-excel MCP tools with exact parameter names for the current workspace.
weight: 80
---

## Conventions {#conventions}

A `?` suffix marks an optional parameter. Numeric row indexes and limits are JSON numbers, not strings. Unless stated otherwise, `file_name` is the imported file's basename.

- Public row indexes are zero-based; see the DuckDB cell-update defect in [Editing and saving](../editing/#requirements).
- `end_row` is exclusive.
- `search.mode` accepts `fulltext`, `exact`, `wildcard`, or `regex`.
- SQL tools require DuckDB or SQLite. One-shot SQL and `execute_sql` must not contain semicolons. `materialize_query` strips all trailing semicolons before validation; embedded or non-trailing semicolons still fail.
- SQL validation is not a filesystem sandbox. DuckDB functions such as `read_text()` can access files readable by the grep-excel process; review SQL and run with least-privilege filesystem or container permissions.
- XLSX export and persistence require `mcp-server`.

## Import and discovery {#discovery}

| Tool | Parameters | Purpose |
|------|------------|---------|
| `import_file` | `file_path: String` | Import a local tabular file, archive, or supported share URL |
| `list_files` | none | List imported files and sheets |
| `get_metadata` | `file_name: String?` | Return sheet and column metadata; omit to inspect all files |
| `get_sheet_sample` | `file_name: String`, `sheet_name: String`, `sample_size: usize?` | Return sample rows; default size 10. Memory uses evenly spaced rows, SQLite uses random order, and DuckDB uses `USING SAMPLE` |
| `get_sheet_data` | `file_name: String`, `sheet_name: String`, `start_row: usize?`, `end_row: usize?`, `columns: Vec<String>?` | Return a paginated, optionally projected row range |

## Search and analysis {#analysis}

| Tool | Parameters | Purpose |
|------|------------|---------|
| `search` | `query: String`, `column: String?`, `sheet: String?`, `mode: String?`, `limit: usize?`, `aggregate: String?`, `invert: bool?`, `context_lines: usize?`, `conditions: Vec<SearchCondition>?` | Search rows with optional context and AND conditions; default limit 100 |
| `execute_sql` | `sql: String`, `limit: usize?` | Execute a validated read-only SQL query; best-effort default cap of 1000 when no `LIMIT` is detected |
| `get_sheet_statistics` | `file_name: String`, `sheet_name: String`, `max_top_values: usize?` | Return row/column counts, nulls, distinct counts, and top values |
| `materialize_query` | `name: String`, `sql: String`, `replace: bool?`, `max_rows: usize?` | Store a read-only query result as a session temp table; `replace` defaults to true |
| `drop_temp_table` | `name: String` | Drop a session temp table |
| `export_query` | `sql: String`, `output_path: String`, `sheet_name: String?` | Write a SQL query result to XLSX; default sheet `Sheet1`; best-effort default cap of 10,000 rows when no `LIMIT` is detected |

`SearchCondition` has `column: String`, `operator: String`, and `value: String`. Supported operators are `=`, `==`, `!=`, `<>`, `ILIKE`, `LIKE`, `>`, `<`, `>=`, and `<=`. Conditions are combined with AND.

## Editing {#editing}

| Tool | Parameters | Purpose |
|------|------------|---------|
| `update_cell` | `file_name: String`, `sheet_name: String`, `row: usize`, `column: String`, `value: String` | Update one cell |
| `update_cells` | `file_name: String`, `sheet_name: String`, `updates: Vec<CellUpdate>` | Update multiple cells |
| `insert_rows` | `file_name: String`, `sheet_name: String`, `start_row: usize`, `rows: Vec<Vec<String>>` | Insert rows at a zero-based position |
| `delete_rows` | `file_name: String`, `sheet_name: String`, `start_row: usize`, `count: usize` | Delete a number of rows |
| `add_column` | `file_name: String`, `sheet_name: String`, `column_name: String`, `default_value: String?` | Append a column |
| `rename_column` | `file_name: String`, `sheet_name: String`, `old_name: String`, `new_name: String` | Rename a column |

`CellUpdate` has `row: usize`, `column: String`, and `value: String`. Memory rejects DOCX, PPTX, and Parquet edits; SQLite and DuckDB do not enforce that restriction. DuckDB cell updates currently have an off-by-one row defect, so prefer Memory or SQLite for editing.

## Persistence {#persistence}

| Tool | Parameters | Purpose |
|------|------------|---------|
| `save_as` | `file_name: String`, `output_path: String`, `sheet_name: String?` | Save to a new XLSX path; omit `sheet_name` for all sheets |
| `save` | `file_name: String`, `sheet_name: String?` | Overwrite the original path; omit `sheet_name` for all sheets |

XLSX persistence rebuilds a workbook from extracted headers and string/number cells. Formulas, styles, merged cells, and other workbook structures are not preserved. Supplying `sheet_name` writes only that sheet. `save` can replace a non-XLSX original with XLSX bytes, so review the original path carefully.

## Examples {#examples}

Search with context and an additional condition:

```json
{
  "tool": "search",
  "params": {
    "query": "Engineering",
    "conditions": [{"column": "Salary", "operator": ">", "value": "12000"}],
    "context_lines": 2,
    "limit": 20
  }
}
```

Materialize and reuse a session result:

```json
[
  {
    "tool": "materialize_query",
    "params": {
      "name": "dept_summary",
      "sql": "SELECT Department, COUNT(*) AS n FROM sheet_1_0 GROUP BY Department",
      "max_rows": 10000
    }
  },
  {
    "tool": "execute_sql",
    "params": {"sql": "SELECT * FROM dept_summary WHERE n > 5"}
  },
  {"tool": "drop_temp_table", "params": {"name": "dept_summary"}}
]
```

> [!WARNING]
> Edit tools change session data, and `save` changes the file on disk. Review the target path and requested operation before allowing an automated client to persist changes.
