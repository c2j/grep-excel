---
title: MCP server
description: Run grep-excel over MCP stdio and connect it to an AI assistant with 19 tools.
weight: 40
---

## Start the server {#start}

MCP support requires the `mcp-server` feature, included in `full`:

```bash
grep_excel --mcp
```

The server communicates over stdio; it is not an HTTP service. Configure an MCP client to launch the binary with `--mcp`.

## Client configuration {#client-config}

Claude Desktop and other clients that use the same `mcpServers` structure can use:

```json
{
  "mcpServers": {
    "grep-excel": {
      "command": "/absolute/path/to/grep_excel",
      "args": ["--mcp"]
    }
  }
}
```

Replace the command with the installed binary path. The process inherits the client's environment and filesystem permissions.

## Typical workflow {#workflow}

1. Call `import_file` with a local path.
2. Call `get_metadata` to inspect worksheets and columns.
3. Use `get_sheet_sample` or `get_sheet_data` to inspect rows.
4. Search with `search`, profile with `get_sheet_statistics`, or query with `execute_sql`.
5. For multi-step analysis, materialize a read-only result with `materialize_query`.
6. Edit only when requested, then persist explicitly with `save_as` or `save`.

Example tool sequence:

```text
import_file(file_path="data.xlsx")
get_metadata(file_name="data.xlsx")
get_sheet_sample(file_name="data.xlsx", sheet_name="Sheet1", sample_size=5)
search(query="ERROR", limit=20)
```

See the [MCP tool reference](../mcp-tools/) for all parameters and nested types.

## Capabilities and boundaries {#boundaries}

- Import, metadata, sampling, pagination, search, profiling, SQL, export, and session temp tables.
- Cell, row, and column edits depend on the selected engine; DuckDB currently has a cell-update row-index defect, so prefer Memory or SQLite. See [Editing and saving](../editing/#requirements).
- `save` overwrites the original import path; `save_as` writes a new path. XLSX persistence is lossy for formulas, styles, merges, and other workbook structures.
- Memory rejects DOCX, PPTX, and Parquet edits. SQLite and DuckDB do not enforce that extension guard; treat these inputs as read-only.
- SQL and temp-table tools require DuckDB or SQLite; Memory-only builds cannot execute SQL.
- SQL validation blocks DDL/DML and multiple statements, but it is not a filesystem sandbox. DuckDB table functions such as `read_text()` can read local files accessible to the process, including through MCP and `--exec`. Review SQL and run with least-privilege filesystem or container permissions.
- Paths, environment variables, and shell-capable client tools remain security boundaries. Review file access and edit requests before allowing automated changes.

## Automation without MCP {#exec}

If a client already speaks JSON, `--exec` can call the same named tools through a separate local dispatcher:

```bash
grep_excel data.xlsx --exec \
  '{"tool":"get_sheet_statistics","params":{"file_name":"data.xlsx","sheet_name":"Sheet1"}}'
```

This is useful for scripts and deterministic pipelines, but it is not full behavioral parity with the MCP server. In particular, `--exec import_file` accepts local paths and does not resolve share URLs; use the MCP server or positional input for those. See [Search and SQL](../search-and-sql/#exec-pipelines) for object and array forms.
