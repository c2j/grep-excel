use std::path::Path;

/// File format identified by extension.
///
/// Used as a zero-cost dispatch tag. `Copy` ensures no allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    /// Excel / ODS formats (calamine): .xlsx .xls .xlsm .xlsb .ods
    Excel,
    /// Comma-separated values (csv crate): .csv
    Csv,
    /// Tab-separated values (csv crate, delimiter=b'\t'): .tsv .tab
    Tsv,
    /// HTML tables (scraper): .html .htm
    Html,
    /// Plain-text heuristic tables: .txt
    Text,
    /// Markdown pipe tables: .md .markdown
    Markdown,
    /// dBase database files: .dbf
    Dbf,
    /// SQLite database files: .sqlite .sqlite3 .db .db3 — user tables/views read-only
    Sqlite,
    /// XML data files: .xml
    Xml,
    /// Word documents (OOXML): .docx — tables extracted from word/document.xml
    Docx,
    /// PowerPoint presentations (OOXML): .pptx — tables extracted from ppt/slides/slideN.xml
    Pptx,
    /// PDF documents (pdfsink-rs): .pdf — table extraction via lattice/text strategies
    Pdf,
    /// Parquet columnar format (Apache Arrow): .parquet — read-only
    Parquet,
}

impl FileFormat {
    /// Detect format from file extension. Returns `None` for unknown extensions
    /// (caller should fall back to calamine as a last resort).
    pub fn from_path(path: &Path) -> Option<Self> {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        if ext.eq_ignore_ascii_case("csv") {
            Some(Self::Csv)
        } else if ext.eq_ignore_ascii_case("tsv") || ext.eq_ignore_ascii_case("tab") {
            Some(Self::Tsv)
        } else if ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm") {
            Some(Self::Html)
        } else if ext.eq_ignore_ascii_case("txt") {
            Some(Self::Text)
        } else if ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown") {
            Some(Self::Markdown)
        } else if ext.eq_ignore_ascii_case("dbf") {
            Some(Self::Dbf)
        } else if ext.eq_ignore_ascii_case("sqlite")
            || ext.eq_ignore_ascii_case("sqlite3")
            || ext.eq_ignore_ascii_case("db")
            || ext.eq_ignore_ascii_case("db3")
        {
            Some(Self::Sqlite)
        } else if ext.eq_ignore_ascii_case("xml") {
            Some(Self::Xml)
        } else if ext.eq_ignore_ascii_case("docx") {
            Some(Self::Docx)
        } else if ext.eq_ignore_ascii_case("pptx") {
            Some(Self::Pptx)
        } else if ext.eq_ignore_ascii_case("pdf") {
            Some(Self::Pdf)
        } else if ext.eq_ignore_ascii_case("parquet") {
            Some(Self::Parquet)
        } else if ext.eq_ignore_ascii_case("xlsx")
            || ext.eq_ignore_ascii_case("xls")
            || ext.eq_ignore_ascii_case("xlsm")
            || ext.eq_ignore_ascii_case("xlsb")
            || ext.eq_ignore_ascii_case("ods")
        {
            Some(Self::Excel)
        } else {
            None
        }
    }

    /// Parse format from a CLI string (for --as flag).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "csv" => Some(Self::Csv),
            "tsv" | "tab" => Some(Self::Tsv),
            "html" | "htm" => Some(Self::Html),
            "txt" | "text" => Some(Self::Text),
            "md" | "markdown" => Some(Self::Markdown),
            "dbf" => Some(Self::Dbf),
            "sqlite" | "sqlite3" | "db" | "db3" => Some(Self::Sqlite),
            "xml" => Some(Self::Xml),
            "docx" => Some(Self::Docx),
            "pptx" => Some(Self::Pptx),
            "pdf" => Some(Self::Pdf),
            "parquet" => Some(Self::Parquet),
            "excel" | "xlsx" | "xls" => Some(Self::Excel),
            _ => None,
        }
    }

    /// Human-readable names accepted by `from_name()`, for help text.
    pub const ALL_NAMES: &[&str] = &[
        "csv", "tsv", "html", "txt", "md", "dbf", "sqlite", "xml", "excel", "docx", "pptx", "pdf",
        "parquet",
    ];

    /// All extensions recognized as table files (for archive filtering).
    /// Derived at compile time from the same extension→format mapping.
    pub const TABLE_EXTENSIONS: &[&str] = &[
        "xlsx", "xls", "xlsm", "xlsb", "ods", "csv", "tsv", "tab", "html", "htm", "txt", "md",
        "markdown", "dbf", "sqlite", "sqlite3", "db", "db3", "xml", "docx", "pptx", "pdf",
        "parquet",
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_name_valid() {
        assert_eq!(FileFormat::from_name("csv"), Some(FileFormat::Csv));
        assert_eq!(FileFormat::from_name("TSV"), Some(FileFormat::Tsv));
        assert_eq!(FileFormat::from_name("Excel"), Some(FileFormat::Excel));
        assert_eq!(FileFormat::from_name("md"), Some(FileFormat::Markdown));
        assert_eq!(FileFormat::from_name("tab"), Some(FileFormat::Tsv));
        assert_eq!(FileFormat::from_name("TEXT"), Some(FileFormat::Text));
        assert_eq!(FileFormat::from_name("htm"), Some(FileFormat::Html));
    }

    #[test]
    fn from_name_invalid() {
        assert_eq!(FileFormat::from_name(""), None);
    }

    #[test]
    fn from_path_docx_pptx() {
        use std::path::Path;
        assert_eq!(
            FileFormat::from_path(Path::new("a.docx")),
            Some(FileFormat::Docx)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("A.DOCX")),
            Some(FileFormat::Docx)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("report.pptx")),
            Some(FileFormat::Pptx)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("DECK.PPTX")),
            Some(FileFormat::Pptx)
        );
    }

    #[test]
    fn from_name_docx_pptx() {
        assert_eq!(FileFormat::from_name("docx"), Some(FileFormat::Docx));
        assert_eq!(FileFormat::from_name("PPTX"), Some(FileFormat::Pptx));
    }

    #[test]
    fn table_extensions_include_docx_pptx() {
        assert!(FileFormat::TABLE_EXTENSIONS.contains(&"docx"));
        assert!(FileFormat::TABLE_EXTENSIONS.contains(&"pptx"));
    }

    #[test]
    fn from_name_pdf() {
        assert_eq!(FileFormat::from_name("pdf"), Some(FileFormat::Pdf));
        assert_eq!(FileFormat::from_name("PDF"), Some(FileFormat::Pdf));
    }

    #[test]
    fn from_path_pdf() {
        use std::path::Path;
        assert_eq!(
            FileFormat::from_path(Path::new("report.pdf")),
            Some(FileFormat::Pdf)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("REPORT.PDF")),
            Some(FileFormat::Pdf)
        );
    }

    #[test]
    fn table_extensions_include_pdf() {
        assert!(FileFormat::TABLE_EXTENSIONS.contains(&"pdf"));
    }

    #[test]
    fn from_name_sqlite_variants() {
        assert_eq!(FileFormat::from_name("sqlite"), Some(FileFormat::Sqlite));
        assert_eq!(FileFormat::from_name("SQLITE3"), Some(FileFormat::Sqlite));
        assert_eq!(FileFormat::from_name("db"), Some(FileFormat::Sqlite));
        assert_eq!(FileFormat::from_name("db3"), Some(FileFormat::Sqlite));
    }

    #[test]
    fn from_path_sqlite_extensions() {
        use std::path::Path;
        assert_eq!(
            FileFormat::from_path(Path::new("data.sqlite")),
            Some(FileFormat::Sqlite)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("DATA.SQLITE3")),
            Some(FileFormat::Sqlite)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("legacy.db")),
            Some(FileFormat::Sqlite)
        );
        assert_eq!(
            FileFormat::from_path(Path::new("backup.DB3")),
            Some(FileFormat::Sqlite)
        );
    }

    #[test]
    fn all_names_contains_sqlite_once() {
        assert_eq!(
            FileFormat::ALL_NAMES
                .iter()
                .filter(|n| **n == "sqlite")
                .count(),
            1
        );
    }

    #[test]
    fn table_extensions_include_sqlite_family() {
        for ext in ["sqlite", "sqlite3", "db", "db3"] {
            assert!(FileFormat::TABLE_EXTENSIONS.contains(&ext));
        }
    }
}
