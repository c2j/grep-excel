---
title: Formats and engines
description: Understand supported file formats, archive imports, compile-time features, and the Memory, SQLite, and DuckDB engines.
weight: 50
---

## File formats {#formats}

| Extensions | Import behavior | Feature / edit boundary |
|------------|-----------------|--------------------------|
| `.xlsx`, `.xls`, `.xlsm`, `.xlsb`, `.ods` | Excel and OpenDocument workbooks | XLSX writing requires `mcp-server`; round-trip guarantees vary by source format and engine |
| `.csv` | Comma-separated values | Search, filter, and query |
| `.tsv`, `.tab` | Tab-separated values | Search, filter, and query |
| `.html`, `.htm` | Each HTML table becomes a sheet; encoding detection includes UTF-8, declared charset, and CJK fallback | Search, filter, and query |
| `.txt` | Heuristic section, separator, and aligned-column table extraction | Search, filter, and query |
| `.md`, `.markdown` | Markdown pipe tables | Search, filter, and query |
| `.dbf` | dBase records | Search, filter, and query |
| `.xml` | Repeated sibling elements become rows; child tags become columns | Search, filter, and query |
| `.docx` | Word tables; merged cells are forward-filled | Read-only in Memory; SQLite and DuckDB lack the extension guard |
| `.pptx` | Each slide's tables become sheets; merged cells are filled | Read-only in Memory; SQLite and DuckDB lack the extension guard |
| `.pdf` | Table extraction with lattice and text strategies | Requires `pdf-support` |
| `.parquet` | Columnar data | Requires `parquet-support`; read-only in Memory, but SQLite and DuckDB lack the extension guard |

Treat DOCX, PPTX, and Parquet inputs as read-only; only Memory enforces this boundary.

Use `--list-tables` after import to inspect the worksheets and columns that were actually detected.

## Force a parser {#force-parser}

`--as` overrides extension detection. It is sticky: it applies to each following file until the next `--as`.

```bash
grep_excel --as csv access.log --as excel dump.dat -t
grep_excel --as tsv exported_data -q "keyword"
grep_excel -r --as csv access.log
```

The pre-Clap scanner currently misreads boolean `-r` / `--repair` as value-taking, and it treats any attached `--option=value` as consuming the following non-option token. Either case can swallow a positional file and lose its sticky `--as` override. Put boolean flags before `--as`, use separate long-option arguments, and place each file immediately after its `--as` value.

Accepted names include `csv`, `tsv`/`tab`, `html`/`htm`, `txt`/`text`, `md`/`markdown`, `dbf`, `xml`, `excel`/`xlsx`/`xls`, `docx`, `pptx`, `pdf`, and `parquet`.

## Archives {#archives}

With `archive-support`, pass an archive directly and grep-excel imports recognizable table files inside it:

```bash
grep_excel audit_2026.zip -q "exception"
grep_excel db_dump.tar.gz -t
grep_excel big_data.zip.001 -t
```

Supported containers include ZIP, TAR, gzip/bzip2/xz/zstd-compressed TAR, and split `.zip.001` / `.zip.002` volumes. Archive members are exposed as separate imported entries.

## Cloud share URLs {#share-urls}

With `share-url`, Kingsoft Docs / WPS share links can be downloaded into the same import pipeline:

```bash
export KDOCS_COOKIE='wps_sid=...; ...'
grep_excel 'https://www.kdocs.cn/l/xxxx' -q "keyword"
```

Use `SHARE_HOSTS` or `--share-hosts` for additional enterprise hosts. A share cookie is a credential: do not commit it, paste it into documentation, or expose it in logs.

## Engines {#engines}

The engine is selected at compile time. If several engine features are enabled, runtime selection prefers DuckDB, then SQLite, then Memory.

| Engine | Feature | SQL | Typical role |
|--------|---------|-----|--------------|
| Memory | `engine-memory` | No | Fast default for search and filtering |
| SQLite | `engine-sqlite` | Yes | Embedded SQL without DuckDB |
| DuckDB | `engine-duckdb` | Yes | Analytical SQL over larger imported datasets |

The `full` feature enables Memory, MCP, share URLs, archives, PDF, Parquet, and XLSX writing. It does **not** enable DuckDB or SQLite.

```bash
# Default: Memory only
cargo build --release -p grep-excel

# Full non-DuckDB feature set
cargo build --release -p grep-excel --features full

# DuckDB with prebuilt library download
DUCKDB_DOWNLOAD_LIB=1 cargo build --release -p grep-excel --no-default-features \
  --features file-dialog,engine-duckdb,mcp-server,share-url,pdf-support
```

`duckdb-bundled` always compiles DuckDB from source. Choose features based on the workflows you need; a larger binary is not automatically a SQL-capable binary.
