---
title: Architecture
description: How the CLI, TUI, REPL, and MCP server share parsers, types, and pluggable SQL engines.
weight: 90
---

## Workspace layout {#layout}

| Path | Responsibility |
|------|----------------|
| `crates/cli` | `grep_excel` binary, Clap arguments, TUI, SQL REPL, `--exec`, `--run`, and MCP server |
| `crates/core` | Format detection, table extraction, archives, shared parameter types, i18n, and search engines |
| `Desktop/` | Separate Tauri v1 + React desktop application with its own version |
| `docs/` | User and developer guides plus this Oink site |

Dependency direction is `cli → core` and `desktop → core`; core must not depend on either frontend.

## Runtime layers {#layers}

```mermaid
flowchart LR
    CLI[One-shot CLI] --> Dispatch[Mode dispatch]
    TUI[Terminal UI] --> Core[grep-excel-core]
    REPL[SQL REPL] --> Core
    EXEC[--exec / --run] --> Dispatch
    MCP[MCP stdio server] --> Core
    Dispatch --> Core
    Core --> Parsers[Format parsers]
    Core --> Engine[SearchEngine]
    Engine --> Memory[Memory]
    Engine --> SQLite[SQLite]
    Engine --> DuckDB[DuckDB]
```

All entry modes use the same parsing and engine abstractions. The MCP parameter structs live in `crates/core/src/types.rs` and are reused by `--exec`, keeping tool schemas aligned. The two dispatchers are separate and do not have complete behavioral parity: MCP `import_file` resolves supported share URLs, while `--exec` imports a local filesystem path.

## SearchEngine contract {#engine-contract}

`SearchEngine` abstracts importing, searching, SQL execution, metadata, statistics, and persistence. Implementations are compiled behind feature flags:

- `engine-memory` provides the default search-oriented backend.
- `engine-sqlite` provides embedded SQL.
- `engine-duckdb` provides analytical SQL.

When multiple engines are present, `DefaultEngine` selects DuckDB first, then SQLite, then Memory. Engine choice is not a runtime configuration flag.

## MCP concurrency {#mcp-concurrency}

The MCP server keeps imported state in `Arc<Mutex<SyncDb>>` and protects the import-path map with an `RwLock`. Tool handlers offload blocking import and engine work with `spawn_blocking`; share-URL resolution and path canonicalization happen before that offload boundary.

## Data flow {#data-flow}

1. Detect a format from the extension or a sticky `--as` override.
2. Extract worksheets or tables into rows and columns.
3. Register internal table names and friendly aliases.
4. Dispatch search, SQL, profiling, export, or edit operations.
5. Render terminal output, write a file, or return an MCP result.

## Extension points {#extension}

- Add a parser in `crates/core` and register its extensions in `format.rs`.
- Add an engine by implementing `SearchEngine` and wiring feature gates through both manifests.
- Add an MCP tool by defining shared params in `types.rs`, registering the handler, and updating user-facing references.
- Keep all user-facing strings in the English and Chinese i18n catalogs.

See [Contributing](../contributing/) for the required build and test commands.
