//! SQLite database file reader.
//!
//! Reads user tables and views from a SQLite 3 database file (`.sqlite`,
//! `.sqlite3`, `.db`, `.db3`) and materializes each one as a `SheetData`
//! with String cells, matching the other input formats. Feature-gated via
//! `sqlite-input`; reuses the bundled rusqlite already in the dependency
//! tree for the `engine-sqlite` feature.
//!
//! Dispatch points (all in `excel.rs`): `parse_file_as`, `parse_file_metadata`
//! (dedicated lightweight branch), `parse_file_repair`, `for_each_sheet_repair`.
//!
//! Design doc: `docs/design-sqlite-input.md`.

use std::path::Path;

#[cfg(feature = "sqlite-input")]
pub fn parse_sqlite(path: &Path) -> anyhow::Result<Vec<crate::excel::SheetData>> {
    // Parser body lands in the follow-up commit of this PR (format plumbing first).
    #[allow(unused_variables)]
    let _ = path;
    anyhow::bail!("{}", crate::i18n::sqlite_not_enabled())
}

#[cfg(not(feature = "sqlite-input"))]
pub fn parse_sqlite(path: &Path) -> anyhow::Result<Vec<crate::excel::SheetData>> {
    #[allow(unused_variables)]
    let _ = path;
    anyhow::bail!("{}", crate::i18n::sqlite_not_enabled())
}

#[cfg(feature = "sqlite-input")]
pub fn parse_sqlite_metadata(path: &Path) -> anyhow::Result<Vec<crate::excel::SheetMetadata>> {
    // Lightweight metadata body lands in the follow-up commit of this PR.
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
