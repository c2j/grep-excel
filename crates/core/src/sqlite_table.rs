//! SQLite database file reader.
//!
//! Reads user tables and views from a SQLite 3 database file (`.sqlite`,
//! `.sqlite3`, `.db`, `.db3`) and materializes each one as a `SheetData`
//! with String cells, matching the other input formats. Feature-gated via
//! `sqlite-input`; reuses the bundled rusqlite already in the dependency
//! tree for the `engine-sqlite` feature.
//!
//! Behavior contract (docs/design-sqlite-input.md, "reject, don't mistranslate"):
//! - objects: `sqlite_master` tables + views, internal `sqlite_%` excluded
//!   (`_` escaped), virtual-table shadow tables (`{vtab}_*`) skipped while the
//!   virtual table itself stays queryable
//! - values: NULL→"", INTEGER→decimal, REAL→f64 Display (matches the Excel
//!   path), TEXT→UTF-8 (named error on invalid bytes), BLOB→lowercase hex
//!   with `0x` prefix
//! - errors: named bilingual i18n messages; mislabeled files are detected by
//!   the 16-byte `SQLite format 3\0` header before any SQL runs; locked
//!   databases fail fast (busy_timeout stays 0); read-only open, so the
//!   source file is never modified

use std::path::Path;

#[cfg(feature = "sqlite-input")]
use crate::excel::{SheetData, SheetMetadata};
#[cfg(feature = "sqlite-input")]
use rusqlite::types::ValueRef;
#[cfg(feature = "sqlite-input")]
use rusqlite::Connection;

/// First 16 bytes of every SQLite 3 database file.
#[cfg(feature = "sqlite-input")]
const SQLITE_MAGIC: &[u8] = b"SQLite format 3\x00";

/// User tables and views in file (creation) order, internal objects excluded.
///
/// `sqlite_%` uses ESCAPE because `_` is a single-char wildcard in LIKE;
/// unescaped `sqlite_%` would also exclude e.g. `sqliteX...` names.
#[cfg(feature = "sqlite-input")]
const USER_OBJECTS_SQL: &str = "SELECT name, type, sql FROM sqlite_master \
     WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' \
     ORDER BY rowid";

/// Check whether the file starts with the SQLite 3 magic header.
///
/// Gives mislabeled files (a Berkeley DB named `.db`, SQLCipher output, plain
/// garbage) a named `sqlite_not_sqlite` error instead of a generic rusqlite
/// failure. Used for error classification only — extension-based dispatch is
/// unchanged.
#[cfg(feature = "sqlite-input")]
enum HeaderProbe {
    /// Valid SQLite 3 header.
    IsSqlite,
    /// Readable file whose header is not `SQLite format 3\0`.
    NotSqlite,
    /// The file could not be read at all (missing, permission denied, ...).
    /// An IO problem is classified separately so it is not misreported as a
    /// format error (design §5: missing/unreadable → `sqlite_open_failed`).
    IoError(std::io::Error),
}

#[cfg(feature = "sqlite-input")]
fn probe_sqlite_header(path: &Path) -> HeaderProbe {
    use std::io::Read;
    let mut file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) => return HeaderProbe::IoError(e),
    };
    let mut header = [0u8; 16];
    match file.read_exact(&mut header) {
        Ok(()) if header == *SQLITE_MAGIC => HeaderProbe::IsSqlite,
        Ok(()) => HeaderProbe::NotSqlite,
        Err(e) => HeaderProbe::IoError(e),
    }
}

/// Quote an identifier for embedding in SQL (double quotes, doubled inside).
#[cfg(feature = "sqlite-input")]
fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// Map a rusqlite error from the open phase to a named error.
#[cfg(feature = "sqlite-input")]
fn map_open_err(path: &Path, err: rusqlite::Error) -> anyhow::Error {
    match err.sqlite_error_code() {
        Some(rusqlite::ErrorCode::DatabaseBusy) | Some(rusqlite::ErrorCode::DatabaseLocked) => {
            anyhow::anyhow!(
                "{}",
                crate::i18n::sqlite_locked(path.display().to_string().as_str())
            )
        }
        Some(rusqlite::ErrorCode::NotADatabase) => {
            anyhow::anyhow!(
                "{}",
                crate::i18n::sqlite_not_sqlite(path.display().to_string().as_str())
            )
        }
        Some(rusqlite::ErrorCode::CannotOpen)
        | Some(rusqlite::ErrorCode::SystemIoFailure)
        | Some(rusqlite::ErrorCode::ReadOnly) => anyhow::anyhow!(
            "{}",
            crate::i18n::sqlite_open_failed(path.display().to_string().as_str(), &err.to_string())
        ),
        _ => anyhow::anyhow!(
            "{}",
            crate::i18n::sqlite_corrupt(path.display().to_string().as_str(), &err.to_string())
        ),
    }
}

/// Map a rusqlite error from the query phase to a named error.
#[cfg(feature = "sqlite-input")]
fn map_sqlite_err(path: &Path, err: rusqlite::Error) -> anyhow::Error {
    match err.sqlite_error_code() {
        Some(rusqlite::ErrorCode::DatabaseBusy) | Some(rusqlite::ErrorCode::DatabaseLocked) => {
            anyhow::anyhow!(
                "{}",
                crate::i18n::sqlite_locked(path.display().to_string().as_str())
            )
        }
        Some(rusqlite::ErrorCode::NotADatabase) => {
            anyhow::anyhow!(
                "{}",
                crate::i18n::sqlite_not_sqlite(path.display().to_string().as_str())
            )
        }
        _ => anyhow::anyhow!(
            "{}",
            crate::i18n::sqlite_corrupt(path.display().to_string().as_str(), &err.to_string())
        ),
    }
}

/// Open the database read-only, after verifying the file header.
///
/// Read-only means the source file is never modified (no `-wal`/`-shm`
/// side effects beyond what reading requires), and the busy timeout is
/// forced to ZERO: rusqlite installs a 5000 ms busy timeout on every open
/// (`inner_connection.rs`), but the contract here is fail-fast — a locked
/// database reports the named error immediately instead of blocking the CLI.
#[cfg(feature = "sqlite-input")]
fn open_read_only(path: &Path) -> anyhow::Result<Connection> {
    match probe_sqlite_header(path) {
        HeaderProbe::IoError(e) => anyhow::bail!(
            "{}",
            crate::i18n::sqlite_open_failed(path.display().to_string().as_str(), &e.to_string())
        ),
        HeaderProbe::NotSqlite => anyhow::bail!(
            "{}",
            crate::i18n::sqlite_not_sqlite(path.display().to_string().as_str())
        ),
        HeaderProbe::IsSqlite => {}
    }
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let conn =
        rusqlite::Connection::open_with_flags(path, flags).map_err(|e| map_open_err(path, e))?;
    conn.busy_timeout(std::time::Duration::ZERO)
        .map_err(|e| map_open_err(path, e))?;
    Ok(conn)
}

/// List user tables and views in creation order.
///
/// Virtual tables (FTS, R*Tree, ...) are kept — they are queryable — but
/// their `{vtab}_`-prefixed shadow tables are skipped: that namespace holds
/// index/compressed data, not user content.
#[cfg(feature = "sqlite-input")]
fn list_user_objects(conn: &Connection, path: &Path) -> anyhow::Result<Vec<String>> {
    let mut stmt = conn
        .prepare(USER_OBJECTS_SQL)
        .map_err(|e| map_sqlite_err(path, e))?;
    let mut cursor = stmt.query([]).map_err(|e| map_sqlite_err(path, e))?;
    let mut names: Vec<String> = Vec::new();
    let mut virtual_tables: Vec<String> = Vec::new();
    while let Some(row) = cursor.next().map_err(|e| map_sqlite_err(path, e))? {
        let name: String = row.get(0).map_err(|e| map_sqlite_err(path, e))?;
        let sql: Option<String> = row.get(2).map_err(|e| map_sqlite_err(path, e))?;
        let is_virtual = sql
            .map(|s| s.to_ascii_lowercase().starts_with("create virtual table"))
            .unwrap_or(false);
        if is_virtual {
            virtual_tables.push(name.clone());
        }
        names.push(name);
    }
    names.retain(|name| {
        !virtual_tables
            .iter()
            .any(|vtab| name.starts_with(&format!("{vtab}_")))
    });
    Ok(names)
}

/// Column names of a table or view via `PRAGMA table_info`, in order.
#[cfg(feature = "sqlite-input")]
fn table_columns(conn: &Connection, path: &Path, name: &str) -> anyhow::Result<Vec<String>> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", quote_ident(name)))
        .map_err(|e| map_sqlite_err(path, e))?;
    let mut cursor = stmt.query([]).map_err(|e| map_sqlite_err(path, e))?;
    let mut columns = Vec::new();
    while let Some(row) = cursor.next().map_err(|e| map_sqlite_err(path, e))? {
        // table_info columns: cid, name, type, notnull, dflt_value, pk
        let col_name: String = row.get(1).map_err(|e| map_sqlite_err(path, e))?;
        columns.push(col_name);
    }
    Ok(columns)
}

/// Convert a SQLite value to a String cell, matching the other input formats.
///
/// REAL uses Rust `f64` Display, identical to the Excel path's
/// `Data::Float => f.to_string()` (2.0 renders as "2"). Invalid UTF-8 in a
/// TEXT value is rejected with a cell-located named error — no lossy
/// replacement, per the "reject, don't mistranslate" contract.
#[cfg(feature = "sqlite-input")]
fn value_to_cell(
    value: ValueRef<'_>,
    table: &str,
    column: &str,
    row_no: usize,
) -> anyhow::Result<String> {
    Ok(match value {
        ValueRef::Null => String::new(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => f.to_string(),
        ValueRef::Text(bytes) => match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            // Named error carries the in-database location of the bad cell.
            Err(_) => {
                return Err(anyhow::anyhow!(
                    "{}",
                    crate::i18n::sqlite_invalid_utf8(table, column, row_no)
                ));
            }
        },
        ValueRef::Blob(bytes) => blob_to_hex(bytes),
    })
}

/// BLOBs render as lowercase hex with a `0x` prefix (empty blob → ""), so
/// binary content stays greppable instead of being skipped or replaced by a
/// placeholder.
#[cfg(feature = "sqlite-input")]
fn blob_to_hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Materialize one table or view as a `SheetData` (name = object name).
///
/// 0-row objects become headers-only sheets (real schema, truthfully empty
/// for grep); 0-column objects (`CREATE TABLE t()`) return None — nothing
/// queryable. `SELECT *` column order matches `PRAGMA table_info` order, so
/// cells align with headers by index.
#[cfg(feature = "sqlite-input")]
fn read_object(conn: &Connection, path: &Path, name: &str) -> anyhow::Result<Option<SheetData>> {
    let mut headers = table_columns(conn, path, name)?;
    if headers.is_empty() {
        return Ok(None);
    }
    let sql = format!("SELECT * FROM {}", quote_ident(name));
    let mut stmt = conn.prepare(&sql).map_err(|e| map_sqlite_err(path, e))?;
    if stmt.column_count() != headers.len() {
        // Defensive: the two schema reads should agree within one connection;
        // if a view aliases differently, trust the statement's own columns.
        headers = stmt.column_names().iter().map(|s| s.to_string()).collect();
    }
    let mut cursor = stmt.query([]).map_err(|e| map_sqlite_err(path, e))?;
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row_no = 0usize;
    while let Some(row) = cursor.next().map_err(|e| map_sqlite_err(path, e))? {
        row_no += 1;
        let mut cells: Vec<String> = Vec::with_capacity(headers.len());
        for (idx, column) in headers.iter().enumerate() {
            let value = row.get_ref(idx).map_err(|e| map_sqlite_err(path, e))?;
            cells.push(value_to_cell(value, name, column, row_no)?);
        }
        rows.push(cells);
    }
    Ok(Some(SheetData {
        name: name.to_string(),
        headers,
        rows,
        col_widths: Vec::new(),
    }))
}

/// Parse a SQLite database file into one `SheetData` per user table/view.
///
/// A database with no user tables or views is a named error (`sqlite_empty_db`).
#[cfg(feature = "sqlite-input")]
pub fn parse_sqlite(path: &Path) -> anyhow::Result<Vec<SheetData>> {
    let conn = open_read_only(path)?;
    let objects = list_user_objects(&conn, path)?;
    if objects.is_empty() {
        anyhow::bail!(
            "{}",
            crate::i18n::sqlite_empty_db(path.display().to_string().as_str())
        );
    }
    let mut sheets = Vec::new();
    for name in objects {
        if let Some(sheet) = read_object(&conn, path, &name)? {
            sheets.push(sheet);
        }
    }
    if sheets.is_empty() {
        // Every object was 0-column; nothing queryable remains.
        anyhow::bail!(
            "{}",
            crate::i18n::sqlite_empty_db(path.display().to_string().as_str())
        );
    }
    Ok(sheets)
}

/// Lightweight metadata: `sqlite_master` + `PRAGMA table_info` + `COUNT(*)`.
///
/// Never materializes row data, so `-t`/`--list-tables` stays fast on large
/// databases. Virtual-table shadow tables are filtered the same as full parse.
#[cfg(feature = "sqlite-input")]
pub fn parse_sqlite_metadata(path: &Path) -> anyhow::Result<Vec<SheetMetadata>> {
    let conn = open_read_only(path)?;
    let objects = list_user_objects(&conn, path)?;
    if objects.is_empty() {
        anyhow::bail!(
            "{}",
            crate::i18n::sqlite_empty_db(path.display().to_string().as_str())
        );
    }
    let mut metas = Vec::new();
    for name in objects {
        let headers = table_columns(&conn, path, &name)?;
        if headers.is_empty() {
            continue;
        }
        let sql = format!("SELECT COUNT(*) FROM {}", quote_ident(&name));
        let count: i64 = conn
            .query_row(&sql, [], |row| row.get(0))
            .map_err(|e| map_sqlite_err(path, e))?;
        metas.push(SheetMetadata {
            name,
            headers,
            row_count: count.max(0) as usize,
        });
    }
    if metas.is_empty() {
        // Every object was 0-column — report the same named error as the full
        // parse instead of an empty list (parity between the two paths).
        anyhow::bail!(
            "{}",
            crate::i18n::sqlite_empty_db(path.display().to_string().as_str())
        );
    }
    Ok(metas)
}

#[cfg(not(feature = "sqlite-input"))]
pub fn parse_sqlite(path: &Path) -> anyhow::Result<Vec<crate::excel::SheetData>> {
    #[allow(unused_variables)]
    let _ = path;
    anyhow::bail!("{}", crate::i18n::sqlite_not_enabled())
}

#[cfg(not(feature = "sqlite-input"))]
pub fn parse_sqlite_metadata(path: &Path) -> anyhow::Result<Vec<crate::excel::SheetMetadata>> {
    #[allow(unused_variables)]
    let _ = path;
    anyhow::bail!("{}", crate::i18n::sqlite_not_enabled())
}
