//! Feature-off contract for SQLite input: the stub reports the named
//! "not enabled" error before touching the filesystem, instead of falling
//! back to the Excel parser.

#![cfg(not(feature = "sqlite-input"))]

use grep_excel_core::excel::parse_file_as;
use grep_excel_core::format::FileFormat;

#[test]
fn sqlite_feature_off_reports_named_error() {
    // A nonexistent path proves the error comes from the stub, not file IO.
    let err = parse_file_as(
        std::path::Path::new("/nonexistent/data.sqlite"),
        Some(FileFormat::Sqlite),
    )
    .expect_err("stub must reject");
    assert!(
        err.to_string().contains("sqlite-input"),
        "named not-enabled error: {}",
        err
    );
}

#[test]
fn sqlite_feature_off_named_error_does_not_read_file() {
    // Same for the metadata dispatch arm.
    let err =
        grep_excel_core::excel::parse_file_metadata(std::path::Path::new("/nonexistent/legacy.db"))
            .expect_err("stub must reject");
    assert!(err.to_string().contains("sqlite-input"));
}
