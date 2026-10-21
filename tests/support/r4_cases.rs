//! R4's cases, shared by `tests/check_sql.rs` (natively) and
//! `tests/sandbox_sql.rs` (in the sandbox, and against the native engine).
#![allow(dead_code)]

/// Queries whose single cell the two engines must give identically: the
/// real-run probe list from the R4 verification (`zz_r4_null.rs`), plus the
/// tolerance edges.
pub const PROBE: &[(&str, &str)] = &[
    ("sql_null", "SELECT NULL"),
    ("text_NULL", "SELECT 'NULL'"),
    ("blob_01", "SELECT x'01'"),
    ("blob_02", "SELECT x'02'"),
    ("text_blob_marker", "SELECT '<blob>'"),
    ("int_20", "SELECT 20"),
    ("text_20", "SELECT '20'"),
    ("real_20", "SELECT 20.0"),
    ("text_20.0", "SELECT '20.0'"),
    ("text_0800", "SELECT '0800'"),
    ("int_800", "SELECT 800"),
    ("real_minus_zero", "SELECT -0.0"),
    ("int_minus_zero", "SELECT -0"),
    ("empty_blob", "SELECT x''"),
];

/// Review Focus 5: the documented number and text tolerances, unchanged by
/// the typed comparison, and a blob that no longer matches the text
/// `'<blob>'`. Each row: the query, a TOML `expected` cell, and whether
/// the one-cell result matches it.
pub const TOLERANCES: &[(&str, &str, bool)] = &[
    // `2` = `2.0`, both ways.
    ("SELECT 2.0", "2", true),
    ("SELECT 2", "2.0", true),
    // `'20.0'` = `20`: decimal text compares as its number.
    ("SELECT '20.0'", "20", true),
    ("SELECT 20", "\"20.0\"", true),
    // `'20'` = `20`: integer-looking text keeps matching the number (decision 5c).
    ("SELECT '20'", "20", true),
    ("SELECT 20", "\"20\"", true),
    ("SELECT 20.0", "\"20\"", true),
    // `'0800'` ≠ `800`: text without a decimal point stays text.
    ("SELECT '0800'", "800", false),
    ("SELECT 800", "\"0800\"", false),
    ("SELECT '0800'", "\"0800\"", true),
    // `-0.0` = `0` where SQLite gives a zero: an integer `-0`, and a real
    // -0.0 that went through a REAL column (SQLite stores it as 0). A bare
    // real -0.0 keeps its sign, as Rust formats it (`-0`), as before.
    ("SELECT -0", "0", true),
    ("SELECT -0", "-0.0", false),
    ("SELECT -0.0", "-0.0", true),
    ("SELECT -0.0", "0", false),
    ("SELECT '-0.0'", "-0.0", true),
    // NULL and the text 'NULL' are told apart; "NULL" still means NULL.
    ("SELECT NULL", "\"NULL\"", true),
    ("SELECT 'NULL'", "\"NULL\"", false),
    ("SELECT 'NULL'", "{text = \"NULL\"}", true),
    ("SELECT NULL", "{text = \"NULL\"}", false),
    ("SELECT NULL", "{null = true}", true),
    ("SELECT 'NULL'", "{null = true}", false),
    // `{text = …}` follows the plain-text rules.
    ("SELECT 20", "{text = \"20.0\"}", true),
    // Blobs compare by their bytes, and never as text.
    ("SELECT x'01'", "{blob = \"01\"}", true),
    ("SELECT x'01'", "{blob = \"02\"}", false),
    ("SELECT x'0aFF'", "{blob = \"0Aff\"}", true),
    ("SELECT x'01'", "\"<blob>\"", false),
    ("SELECT '<blob>'", "\"<blob>\"", true),
    ("SELECT '<blob>'", "{blob = \"01\"}", false),
    ("SELECT x''", "{blob = \"\"}", true),
    ("SELECT x''", "\"\"", false),
    ("SELECT x'41'", "\"A\"", false),
];

/// A TOML `expected` cell, parsed as `expected = [[cell]]` would be.
pub fn toml_cell(cell: &str) -> toml::Value {
    let t: toml::Table = toml::from_str(&format!("v = {cell}")).unwrap();
    t["v"].clone()
}
