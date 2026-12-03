---
title: Editing and saving
description: Update cells, rows, and columns through MCP or --exec, then save safely with save_as or save.
weight: 60
---

## Requirements {#requirements}

Running the MCP server or persisting XLSX files requires the `mcp-server` feature, included in `full`. `--exec` itself is available in the default build; session edits depend on the selected engine, while `save`, `save_as`, and `export_query` require XLSX writing support. SQL-backed operations also require DuckDB or SQLite.

Memory rejects edits to `.docx`, `.pptx`, and `.parquet` inputs. SQLite and DuckDB do not apply that extension guard, so treat those inputs as read-only rather than relying on engine enforcement.

Public row indexes are zero-based, and Memory and SQLite honor that convention for cell updates. DuckDB currently has an off-by-one defect in `update_cell` and `update_cells`: row `0` affects no data row, while row `1` updates the second data row. Use Memory or SQLite for editing until this is fixed. `start_row` is the position where an insert or delete begins; `end_row` in `get_sheet_data` is exclusive.

## Cell updates {#cell-updates}

```bash
grep_excel data.xlsx --exec '{
  "tool":"update_cell",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","row":0,"column":"Name","value":"Alice"}
}'

grep_excel data.xlsx --exec '{
  "tool":"update_cells",
  "params":{
    "file_name":"data.xlsx",
    "sheet_name":"Sheet1",
    "updates":[
      {"row":0,"column":"Name","value":"Alice"},
      {"row":1,"column":"Department","value":"Engineering"}
    ]
  }
}'
```

## Rows and columns {#rows-columns}

```bash
grep_excel data.xlsx --exec '{
  "tool":"insert_rows",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","start_row":4,"rows":[["Bob","Engineering","Engineer"]]}
}'

grep_excel data.xlsx --exec '{
  "tool":"delete_rows",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","start_row":2,"count":3}
}'

grep_excel data.xlsx --exec '{
  "tool":"add_column",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","column_name":"Status","default_value":"Active"}
}'

grep_excel data.xlsx --exec '{
  "tool":"rename_column",
  "params":{"file_name":"data.xlsx","sheet_name":"Sheet1","old_name":"Department","new_name":"Team"}
}'
```

## Persist changes {#persist}

Edits remain in the imported session until you save them. XLSX persistence rebuilds a workbook from extracted headers and string/number cells; formulas, styles, merged cells, and other workbook structures are not preserved. Numeric-looking strings may also be written as numbers.

```bash
# Write a new workbook, preserving the original
grep_excel data.xlsx --exec '{
  "tool":"save_as",
  "params":{"file_name":"data.xlsx","output_path":"data_modified.xlsx"}
}'

# Overwrite the original path
grep_excel data.xlsx --exec '{
  "tool":"save",
  "params":{"file_name":"data.xlsx"}
}'
```

> [!WARNING]
> `save` overwrites the original import path. If that path is not an XLSX file, it is replaced with XLSX bytes. Supplying `sheet_name` to `save` or `save_as` writes only that sheet. Prefer `save_as` for exploratory or automated changes, and keep a backup of irreplaceable workbooks.

## Export a query {#export-query}

`export_query` runs a read-only SQL query and writes the result to a new XLSX file:

```bash
grep_excel data.xlsx --exec '{
  "tool":"export_query",
  "params":{
    "sql":"SELECT * FROM sheet_1_0 WHERE Department = '\''Engineering'\''",
    "output_path":"engineering.xlsx",
    "sheet_name":"Engineering"
  }
}'
```

SQL export requires a SQL-capable engine and XLSX writing support. Execution applies a best-effort default cap of 10,000 rows when no `LIMIT` is detected; an explicit `LIMIT` is honored. An empty result is an error rather than an empty workbook.
