//! Integration tests for SQLite database file input (issue #58).
//!
//! Fixtures are generated at runtime with rusqlite — no binary fixtures are
//! committed. Tests go through the public dispatch surface (`parse_file_as`,
//! `parse_file_metadata`) so the format plumbing is covered end to end.

#![cfg(feature = "sqlite-input")]

use grep_excel_core::excel::{parse_file, parse_file_as, parse_file_metadata, parse_file_repair};
use grep_excel_core::format::FileFormat;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn tmp_dir(name: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join(name);
    (dir, path)
}

fn write_db(path: &Path, stmts: &[&str]) {
    let conn = Connection::open(path).expect("open fixture db");
    for stmt in stmts {
        conn.execute_batch(stmt).expect("exec fixture stmt");
    }
}

fn parse_sqlite_as(path: &Path) -> anyhow::Result<Vec<grep_excel_core::excel::SheetData>> {
    parse_file_as(path, Some(FileFormat::Sqlite))
}

fn single_table_db(name: &str) -> (TempDir, PathBuf) {
    let (dir, db) = tmp_dir(name);
    write_db(
        &db,
        &[
            "CREATE TABLE albums (id INTEGER PRIMARY KEY, title TEXT, year INTEGER);",
            "INSERT INTO albums VALUES (1, 'Kind of Blue', 1959), (2, 'A Love Supreme', 1965);",
        ],
    );
    (dir, db)
}

#[test]
fn sqlite_single_table_imports() {
    let (_dir, db) = single_table_db("single.sqlite");
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "albums");
    assert_eq!(sheets[0].headers, vec!["id", "title", "year"]);
    assert_eq!(sheets[0].rows.len(), 2);
    assert_eq!(sheets[0].rows[0], vec!["1", "Kind of Blue", "1959"]);
}

#[test]
fn sqlite_multi_table_order_follows_master() {
    let (_dir, db) = tmp_dir("multi.db");
    write_db(
        &db,
        &[
            "CREATE TABLE zz_first (a INTEGER);",
            "CREATE TABLE aa_second (b INTEGER);",
            "CREATE TABLE mm_third (c INTEGER);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    let names: Vec<&str> = sheets.iter().map(|s| s.name.as_str()).collect();
    // sqlite_master (creation) order, not alphabetical.
    assert_eq!(names, vec!["zz_first", "aa_second", "mm_third"]);
}

#[test]
fn sqlite_view_is_searchable() {
    let (_dir, db) = tmp_dir("with_view.sqlite");
    write_db(
        &db,
        &[
            "CREATE TABLE scores (name TEXT, score INTEGER);",
            "INSERT INTO scores VALUES ('low', 3), ('high', 9);",
            "CREATE VIEW high_scores AS SELECT name FROM scores WHERE score > 5;",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets.len(), 2);
    let view = sheets
        .iter()
        .find(|s| s.name == "high_scores")
        .expect("view sheet");
    assert_eq!(view.headers, vec!["name"]);
    assert_eq!(view.rows, vec![vec!["high"]]);
}

#[test]
fn sqlite_internal_tables_excluded() {
    let (_dir, db) = tmp_dir("internal.db");
    write_db(
        &db,
        &[
            // AUTOINCREMENT creates sqlite_sequence; ANALYZE creates sqlite_stat1.
            "CREATE TABLE t (id INTEGER PRIMARY KEY AUTOINCREMENT, note TEXT);",
            "INSERT INTO t (note) VALUES ('a'), ('b');",
            "ANALYZE;",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(
        sheets.len(),
        1,
        "internal sqlite_* tables excluded: {sheets:?}"
    );
    assert_eq!(sheets[0].name, "t");
    assert_eq!(sheets[0].rows.len(), 2);
}

#[test]
fn sqlite_null_maps_to_empty_string() {
    let (_dir, db) = tmp_dir("nulls.sqlite");
    write_db(
        &db,
        &[
            "CREATE TABLE n (a TEXT, b INTEGER);",
            "INSERT INTO n VALUES (NULL, NULL), ('x', 7);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets[0].rows[0], vec!["", ""]);
    assert_eq!(sheets[0].rows[1], vec!["x", "7"]);
}

#[test]
fn sqlite_blob_maps_to_hex() {
    let (_dir, db) = tmp_dir("blobs.sqlite");
    write_db(
        &db,
        &[
            "CREATE TABLE b (data BLOB);",
            "INSERT INTO b VALUES (x'DE00ADBEEF'), (x''), (NULL);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets[0].rows[0][0], "0xde00adbeef");
    // Empty blob renders as empty, like NULL.
    assert_eq!(sheets[0].rows[1][0], "");
    assert_eq!(sheets[0].rows[2][0], "");
}

#[test]
fn sqlite_chinese_text_roundtrip() {
    let (_dir, db) = tmp_dir("chinese.db");
    write_db(
        &db,
        &[
            "CREATE TABLE zh (word TEXT);",
            "INSERT INTO zh VALUES ('中文关键词'), ('東京タワー');",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets[0].rows[0][0], "中文关键词");
    assert_eq!(sheets[0].rows[1][0], "東京タワー");
}

#[test]
fn sqlite_real_display_matches_excel_path() {
    let (_dir, db) = tmp_dir("reals.db");
    write_db(
        &db,
        &[
            "CREATE TABLE r (v REAL);",
            "INSERT INTO r VALUES (2.0), (0.1), (-3.5);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    // Rust f64 Display, same as the Excel path's Data::Float => f.to_string().
    assert_eq!(sheets[0].rows, vec![vec!["2"], vec!["0.1"], vec!["-3.5"]]);
}

#[test]
fn sqlite_empty_db_named_error() {
    let (_dir, db) = tmp_dir("empty.db");
    // Write the header without creating any user object.
    let conn = Connection::open(&db).expect("open");
    conn.execute_batch("PRAGMA user_version = 1;")
        .expect("pragma");
    drop(conn);
    let err = parse_sqlite_as(&db).expect_err("empty db must error");
    let msg = err.to_string();
    assert!(msg.contains(&db.display().to_string()), "named path: {msg}");
    assert!(
        msg.contains("用户表") || msg.contains("user tables"),
        "empty-db error: {msg}"
    );
}

#[test]
fn sqlite_corrupt_db_named_error() {
    let (_dir, db) = single_table_db("corrupt.db");
    // Corrupt the second page (the table root): page 1 (header + schema) stays valid.
    let mut bytes = std::fs::read(&db).expect("read fixture");
    assert!(bytes.len() > 4096, "fixture spans two pages");
    for byte in &mut bytes[4096..] {
        *byte = 0;
    }
    std::fs::write(&db, &bytes).expect("write corrupt fixture");
    let err = parse_sqlite_as(&db).expect_err("corrupt db must error");
    let msg = err.to_string();
    assert!(msg.contains(&db.display().to_string()), "named path: {msg}");
    assert!(
        msg.contains("损坏") || msg.contains("corrupt"),
        "corrupt error: {msg}"
    );
}

#[test]
fn sqlite_mislabeled_extension_rejected() {
    let (_dir, db) = tmp_dir("fake.db");
    std::fs::write(&db, b"just a plain text file pretending to be a database").expect("write");
    // Explicit --as sqlite
    let err = parse_sqlite_as(&db).expect_err("mislabeled file must error");
    let msg = err.to_string();
    assert!(msg.contains(&db.display().to_string()), "named path: {msg}");
    assert!(msg.contains("SQLite format 3"), "not-sqlite error: {msg}");
    // Auto-dispatch through the .db extension takes the same named path.
    let err = parse_file(&db).expect_err("mislabeled file must error");
    assert!(err.to_string().contains("SQLite format 3"));
}

#[cfg(unix)]
#[test]
fn sqlite_locked_db_named_error() {
    let (_dir, db) = single_table_db("locked.db");
    let holder = Connection::open(&db).expect("open holder");
    holder
        .execute_batch("BEGIN EXCLUSIVE; INSERT INTO albums VALUES (9, 'held', 2000);")
        .expect("exclusive transaction");
    // While the exclusive lock is held, parsing fails fast with the named
    // locked error. rusqlite installs a 5000 ms busy timeout on every open;
    // the contract forces it to ZERO, so the named error must arrive well
    // within the default wait (regression guard for the fail-fast behavior).
    let start = std::time::Instant::now();
    let err = parse_sqlite_as(&db).expect_err("locked db must error");
    let elapsed = start.elapsed();
    let msg = err.to_string();
    assert!(msg.contains(&db.display().to_string()), "named path: {msg}");
    assert!(
        msg.contains("锁") || msg.contains("locked") || msg.contains("busy"),
        "locked error: {msg}"
    );
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "locked db must fail fast (busy_timeout ZERO), took {elapsed:?}"
    );
    // Releasing the holder rolls the uncommitted insert back; parsing works.
    drop(holder);
    let sheets = parse_sqlite_as(&db).expect("parse after release");
    assert_eq!(
        sheets[0].rows.len(),
        2,
        "fixture rows only — held row rolled back"
    );
    assert!(
        !sheets[0]
            .rows
            .iter()
            .any(|row| row.contains(&"held".to_string())),
        "uncommitted insert must not survive"
    );
}

#[test]
fn sqlite_invalid_utf8_named_error() {
    let (_dir, db) = tmp_dir("bad_utf8.db");
    write_db(
        &db,
        &[
            "CREATE TABLE t (note TEXT);",
            // CAST blob→TEXT keeps raw bytes and the TEXT storage class.
            "INSERT INTO t VALUES (CAST(x'ff' AS TEXT));",
        ],
    );
    let err = parse_sqlite_as(&db).expect_err("invalid UTF-8 must error");
    let msg = err.to_string();
    assert!(msg.contains("UTF-8"), "utf8 error: {msg}");
    assert!(
        msg.contains("'t'") && msg.contains("'note'"),
        "cell located: {msg}"
    );
}

#[test]
fn sqlite_metadata_uses_count_no_rows() {
    let (_dir, db) = tmp_dir("meta.db");
    write_db(
        &db,
        &[
            "CREATE TABLE a (x INTEGER);",
            "INSERT INTO a VALUES (1), (2), (3);",
            "CREATE TABLE b (y INTEGER);",
            "INSERT INTO b VALUES (1), (2), (3), (4), (5);",
            "CREATE VIEW v AS SELECT x FROM a;",
        ],
    );
    let metas = parse_file_metadata(&db).expect("metadata");
    let by_name: Vec<(&str, usize)> = metas
        .iter()
        .map(|m| (m.name.as_str(), m.row_count))
        .collect();
    assert_eq!(
        by_name,
        vec![("a", 3), ("b", 5), ("v", 3)],
        "metadata lists tables and views with COUNT-based row counts"
    );
    assert_eq!(metas[0].headers, vec!["x"]);
}

#[test]
fn sqlite_repair_path_parses_normally() {
    let (_dir, db) = single_table_db("repair.db");
    // Repair routes SQLite through the normal parser, like pdf/parquet.
    let sheets = parse_file_repair(&db).expect("repair parse");
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "albums");
}

#[test]
fn sqlite_quoted_and_special_names_roundtrip() {
    let (_dir, db) = tmp_dir("weird_names.db");
    write_db(
        &db,
        &[
            "CREATE TABLE \"order details\" (\"col\"\"1\" INTEGER, val TEXT);",
            "INSERT INTO \"order details\" VALUES (1, 'x');",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].name, "order details");
    assert_eq!(sheets[0].headers, vec!["col\"1", "val"]);
    assert_eq!(sheets[0].rows[0], vec!["1", "x"]);
}

// ── F3: IO failures are named as open failures, not format errors ──────────

#[test]
fn sqlite_missing_file_reports_open_failed_not_format_error() {
    let (_dir, db) = tmp_dir("does_not_exist.db");
    let err = parse_sqlite_as(&db).expect_err("missing file must error");
    let msg = err.to_string();
    assert!(
        msg.contains("打开") || msg.contains("open"),
        "open-failed wording: {msg}"
    );
    assert!(
        !msg.contains("SQLite format 3"),
        "missing file must not be misreported as a format error: {msg}"
    );
}

#[cfg(unix)]
#[test]
fn sqlite_unreadable_file_reports_open_failed() {
    use std::os::unix::fs::PermissionsExt;
    let (_dir, db) = single_table_db("noperm.db");
    std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    match parse_sqlite_as(&db) {
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains("打开") || msg.contains("open"),
                "open-failed wording: {msg}"
            );
            assert!(
                !msg.contains("SQLite format 3"),
                "unreadable file must not be misreported as a format error: {msg}"
            );
        }
        // Running as root ignores permission bits; the probe is void there.
        Ok(_) => {}
    }
    let _ = std::fs::set_permissions(&db, std::fs::Permissions::from_mode(0o644));
}

// ── F4: regression locks for R2 (shadow tables / virtual tables) ──────────

#[test]
fn sqlite_fts5_shadow_tables_skipped_and_vtab_imported() {
    let (_dir, db) = tmp_dir("fts.db");
    write_db(
        &db,
        &[
            "CREATE TABLE regular (note TEXT);",
            "INSERT INTO regular VALUES ('plain row');",
            // Bundled rusqlite compiles with SQLITE_ENABLE_FTS5. FTS5 creates
            // five shadow tables (docs_data/_idx/_content/_docsize/_config).
            "CREATE VIRTUAL TABLE docs USING fts5(title);",
            "INSERT INTO docs (title) VALUES ('searchable document text');",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    let names: Vec<&str> = sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        sheets.len(),
        2,
        "vtab imported, shadow tables skipped: {names:?}"
    );
    assert!(names.contains(&"docs"), "virtual table imported: {names:?}");
    assert!(names.contains(&"regular"));
    for shadow in [
        "docs_data",
        "docs_idx",
        "docs_content",
        "docs_docsize",
        "docs_config",
    ] {
        assert!(!names.contains(&shadow), "shadow table skipped: {names:?}");
    }
    // The virtual table's content is reachable through the normal pipeline.
    let docs = sheets
        .iter()
        .find(|s| s.name == "docs")
        .expect("docs sheet");
    assert!(docs
        .rows
        .iter()
        .any(|row| row.iter().any(|c| c.contains("searchable document text"))));
}

// ── F4: regression lock for R3 (0-row objects → headers-only sheets) ──────

#[test]
fn sqlite_zero_row_table_returns_headers_only() {
    let (_dir, db) = tmp_dir("zero_rows.db");
    write_db(
        &db,
        &[
            "CREATE TABLE empty_t (id INTEGER, label TEXT);",
            "CREATE TABLE has_data (v INTEGER);",
            "INSERT INTO has_data VALUES (42);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(sheets.len(), 2);
    let empty = sheets
        .iter()
        .find(|s| s.name == "empty_t")
        .expect("0-row table keeps its sheet");
    assert_eq!(empty.headers, vec!["id", "label"]);
    assert!(
        empty.rows.is_empty(),
        "headers-only, no rows: {:?}",
        empty.rows
    );
}

#[test]
fn sqlite_all_zero_row_db_parses_without_error() {
    let (_dir, db) = tmp_dir("all_zero.db");
    write_db(&db, &["CREATE TABLE only_empty (a INTEGER, b TEXT);"]);
    // R3: no error for a database whose only table has zero rows —
    // only zero user objects produce sqlite_empty_db.
    let sheets = parse_sqlite_as(&db).expect("all-0-row db parses");
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].headers, vec!["a", "b"]);
    assert!(sheets[0].rows.is_empty());
}

// ── F4: regression lock for the `sqlite\_%` LIKE ESCAPE ───────────────────

#[test]
fn sqlite_sqlite_prefix_lookalike_not_excluded() {
    let (_dir, db) = tmp_dir("lookalike.db");
    write_db(
        &db,
        &[
            // Only the literal `sqlite_` prefix is reserved by SQLite, so
            // this name is creatable. An unescaped `sqlite_%` LIKE pattern
            // would swallow it (`sqlite` + any 1 char + anything); the
            // ESCAPEd pattern in USER_OBJECTS_SQL must keep it.
            "CREATE TABLE sqliteX_lookalike (a INTEGER);",
            "INSERT INTO sqliteX_lookalike VALUES (7);",
        ],
    );
    let sheets = parse_sqlite_as(&db).expect("parse");
    assert_eq!(
        sheets.len(),
        1,
        "lookalike table must not be excluded by the internal-name filter: {sheets:?}"
    );
    assert_eq!(sheets[0].name, "sqliteX_lookalike");
    assert_eq!(sheets[0].rows[0][0], "7");
}
