---
title: CLI reference
description: Exact command-line options and dispatch behavior for the current grep-excel workspace.
weight: 70
---

## Usage {#usage}

```text
grep_excel [FILES...] [OPTIONS]
```

With no action flag, grep-excel starts the TUI. Action dispatch follows this precedence: `--exec` → `--run` → `--mcp` → `--list-tables` → `--interactive` → `--sql` → `--query` → TUI.

One-shot `--sql` accepts a single statement without a terminating semicolon. The interactive REPL uses semicolons as statement terminators.

## Options {#options}

| Option | Description |
|--------|-------------|
| `-i`, `--interactive` | Start the multi-line SQL REPL |
| `--no-history` | Disable persistent REPL history for this session |
| `-q`, `--query <QUERY>` | Search query |
| `-c`, `--column <COLUMN>` | Restrict search to a column |
| `-s`, `--sheet <SHEET>` | Restrict search to a sheet |
| `-m`, `--mode <MODE>` | `fulltext` (default), `exact`, `wildcard`, or `regex` |
| `-v`, `--invert` | Return non-matching rows |
| `-e`, `--export <PATH>` | Export search or SQL results to CSV; in `--run` mode, export one full workbook when writing is enabled |
| `-x`, `--sql <QUERY>` | Execute one read-only SQL statement without a semicolon; accepted prefixes and syntax depend on the engine |
| `-t`, `--list-tables` | List imported tables, aliases, and columns |
| `-f`, `--format <FORMAT>` | Accept `markdown` (default), `pretty`, `json`, or `simple`; see the mode-specific behavior below |
| `-g`, `--aggregate <COL>` | Report frequencies of non-empty values in a column among matches |
| `-E`, `--exec <JSON>` | Run one MCP tool object or an array of tool objects |
| `-X`, `--run <CMD>` | Run a shell command for each matched row |
| `--run-output-column <COL>` | Store command stdout in a new or existing column for `--query` rows; SQL rows lack writeback identifiers |
| `--mcp` | Start the MCP server over stdio |
| `-r`, `--repair` | Attempt to repair damaged XLSX files before import |
| `--kdocs-cookie <COOKIE>` | Cookie for Kingsoft Docs share downloads; requires `share-url` |
| `--share-hosts <HOSTS>` | Comma-separated additional enterprise share hosts |
| `--as <FORMAT>` | Sticky parser override for following positional files |
| `-h`, `--help` | Show help |
| `-V`, `--version` | Show version |

`--as` is parsed before Clap and therefore does not appear in the generated option list. It applies until the next `--as`; files without an override use extension detection. The pre-Clap scanner treats boolean `-r` / `--repair` as value-taking and treats any attached `--option=value` as consuming the following non-option token. Either behavior can swallow a positional file and lose its sticky `--as` override. Put boolean flags before `--as`, use separate long-option arguments, and place each file immediately after its `--as` value, for example `grep_excel -r --as csv access.log`.

## Search modes {#search-modes}

| Mode | Matching rule |
|------|---------------|
| `fulltext` | Literal case-insensitive substring in Memory; unescaped `LIKE`/`ILIKE` in DuckDB and SQLite, where `%` and `_` are wildcards |
| `exact` | Case-sensitive whole-cell equality |
| `wildcard` | Case-insensitive `%` / `_` patterns in Memory and SQLite; case-sensitive `%` / `_` patterns in DuckDB |
| `regex` | Case-insensitive Rust regex |

## Output formats {#output-formats}

| Format | One-shot search and SQL | `--exec` |
|--------|-------------------------|----------|
| `markdown` | Markdown table; default | Markdown for supported tabular tools |
| `pretty` | Aligned human-readable terminal table | Markdown table for supported tabular tools |
| `json` | Accepted, but currently rendered as Markdown | Structured JSON; default unless separate `--format <FORMAT>` or `-f <FORMAT>` is supplied |
| `simple` | Accepted, but currently rendered as Markdown | TSV-style output for supported tabular tools |

`--exec` recognizes only separate format tokens. Attached forms such as `--format=simple` are not detected and leave the output at JSON.

## Examples {#examples}

```bash
grep_excel data.xlsx -q "keyword"
grep_excel a.xlsx b.xlsx -c "Name" -m exact
grep_excel awr_report.html -x "SELECT * FROM \"CPU Load\" LIMIT 20"
grep_excel sales.zip -q "Refund" -g "Department"
grep_excel data.xlsx -q "ERROR" --run './analyzer ${Message}'
grep_excel data.xlsx employees.xlsx -i
grep_excel --mcp
grep_excel --exec help
```

Placeholders such as `${Message}` are already shell-escaped; do not add another pair of quotes. With multiple imported files, `--run --export` writes each workbook to the same path, so use one file per export path. SQL-selected rows cannot reliably use `--run-output-column`; see [Search and SQL](../search-and-sql/#run-commands).

## Feature-dependent flags {#feature-flags}

- `--mcp` requires `mcp-server`; XLSX-writing tools such as `export_query`, `save`, and `save_as` require it as well.
- `--exec` itself can run read and search tools in the default build; SQL tools still need a SQL-capable engine. Its `import_file` dispatcher accepts local paths, not share URLs.
- Archive inputs need `archive-support`.
- PDF and Parquet inputs need `pdf-support` and `parquet-support`.
- Share URLs need `share-url`.
- SQL needs `engine-duckdb` or `engine-sqlite`; Memory-only binaries cannot run `--sql`, SQL REPL queries, or SQL tools.

Run `grep_excel --help` against the exact binary you distribute; its build features determine the available behavior.
