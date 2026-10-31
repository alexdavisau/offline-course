//! Runs each case's `_lib/casecheck.py` on working copies: correct variants must pass,
//! typical mistakes must fail with their nudge and without the answer.
//! The rows live in `tests/support/case_mistakes.rs`, which the parity
//! oracle (`tests/sandbox_parity.rs`) runs in the sandbox too.

#![cfg(feature = "local")]

use std::fs;
use std::path::Path;
use std::process::Command;

#[path = "support/case_mistakes.rs"]
mod case_mistakes;
use case_mistakes::Row;

fn fails(module: &str, mode: &str, arg: &str, file: &str, content: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let module_dir = root.join("modules").join(module);
    let work = tempfile::tempdir().unwrap();
    fs::write(work.path().join(file), content).unwrap();
    let out = Command::new("python3")
        .arg("-B")
        .arg(module_dir.join("_lib/casecheck.py"))
        .args([mode, arg])
        .env("MODULE_DIR", &module_dir)
        .env("WORK_DIR", work.path())
        .current_dir(work.path())
        .output()
        .expect("python3 should run");
    assert!(
        out.status.success(),
        "{module} {mode} {arg} crashed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.trim_start().starts_with("{\"fail\""))
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).expect("well-formed fail line");
            v["fail"].as_str().expect("fail is a string").to_string()
        })
        .collect()
}

fn run_table(rows: &[Row]) {
    let mut problems = Vec::new();
    for (module, mode, arg, file, content, expected) in rows {
        let got = fails(module, mode, arg, file, content);
        let ok = if expected.is_empty() {
            got.is_empty()
        } else {
            got.len() == 1 && got[0].contains(expected)
        };
        if !ok {
            problems.push(format!(
                "{module} {mode} {arg}: {content:?}\n  want {expected:?}\n  got  {got:?}"
            ));
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn case_0_clues() {
    run_table(&case_mistakes::case_0_clues());
}

#[test]
fn case_0_accusation() {
    run_table(&case_mistakes::case_0_accusation());
}

#[test]
fn case_1_as_of() {
    run_table(&case_mistakes::case_1_as_of());
}

#[test]
fn case_1_gave_up() {
    run_table(&case_mistakes::case_1_gave_up());
}

#[test]
fn case_1_wrong_clock() {
    run_table(&case_mistakes::case_1_wrong_clock());
}

#[test]
fn case_1_the_threshold() {
    run_table(&case_mistakes::case_1_the_threshold());
}

#[test]
fn case_1_the_mute() {
    run_table(&case_mistakes::case_1_the_mute());
}

#[test]
fn case_1_accusation() {
    run_table(&case_mistakes::case_1_accusation());
}

/// SQLite says "misuse of aggregate" for a nested aggregate too: the HAVING
/// nudge only belongs to a query with a WHERE.
#[test]
fn aggregate_nudge_needs_a_where() {
    let rows = case_mistakes::case_1_aggregate_nudges();
    // The table's own rule (one fail line holding the nudge) first.
    run_table(&rows);
    let (_, _, _, _, first, _) = &rows[0];
    let got = fails("case-1", "rows", "the-mute", "query.sql", first);
    assert!(
        got[0].ends_with("aggregates go in HAVING, not WHERE"),
        "{got:?}"
    );
    for (_, _, _, _, sql, _) in &rows[1..] {
        let got = fails("case-1", "rows", "the-mute", "query.sql", sql);
        assert!(!got[0].contains("HAVING"), "{sql}: {got:?}");
    }
}

/// R4: in both case modules' engines, the text 'NULL' is not a missing
/// value and a blob is its bytes, while a NULL, numbers and text digits
/// compare as before; a nudge keyed "NULL" (case-1's corrected count) still
/// fires only on a real NULL.
#[test]
fn case_text_null_does_not_match_missing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let probe = r#"
import sqlite3, sys
sys.path.insert(0, sys.argv[1])
import casecheck as c
db = sqlite3.connect(":memory:")
def rows(sql):
    return [tuple(c.cell(v) for v in r) for r in db.execute(sql).fetchall()]
want = [("Ann", None)]
assert c.same_rows(rows("SELECT 'Ann', NULL"), want)
assert not c.same_rows(rows("SELECT 'Ann', 'NULL'"), want)
assert not c.same_rows(rows("SELECT 'Ann', NULL"), [("Ann", "NULL")])
assert c.same_rows(rows("SELECT 'Ann', 'NULL'"), [("Ann", "NULL")])
assert rows("SELECT NULL, 'NULL', x'01ff', x''") == [("NULL", "'NULL'", "x'01ff'", "x''")]
assert c.same_rows(rows("SELECT x'01'"), [(b"\x01",)])
assert not c.same_rows(rows("SELECT 'x''01'''"), [(b"\x01",)])
assert c.cell("x'01'") == "'x''01'''" and c.cell("'NULL'") == "'''NULL'''" and c.cell("it's") == "it's"
assert not c.same_rows(rows("SELECT x'02'"), [(b"\x01",)])
assert not c.same_rows(rows("SELECT '<blob>'"), [(b"\x01",)])
for sql in ("SELECT 20", "SELECT '20'", "SELECT 20.0", "SELECT '20.0'"):
    assert c.same_rows(rows(sql), [(20,)]), sql
print("ok")
"#;
    for module in ["case-0", "case-1"] {
        let lib = root.join("modules").join(module).join("_lib");
        let out = Command::new("python3")
            .args(["-I", "-B", "-c", probe])
            .arg(&lib)
            .output()
            .expect("python3 should run");
        assert!(
            // Windows Python prints "ok\r\n".
            out.status.success() && String::from_utf8_lossy(&out.stdout).trim_end() == "ok",
            "{module}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    // case-1's corrected count: a real NULL gets the keyed nudge, the text
    // 'NULL' the general one.
    let accuse = |count: &str| {
        let text =
            format!("-- Corrected count\nSELECT {count} FROM depot_daily LIMIT 1;\n-- Stretch\n");
        fails("case-1", "accuse", "count", "accusation.sql", &text)
    };
    let null = accuse("NULL");
    assert!(
        null.len() == 1 && null[0].contains("the warehouse has nothing after Monday"),
        "{null:?}"
    );
    let text = accuse("'NULL'");
    assert!(
        text.len() == 1 && text[0].starts_with("your count is 'NULL', which isn't"),
        "{text:?}"
    );
}
