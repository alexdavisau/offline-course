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
    let got = fails(
        "case-1",
        "rows",
        "the-mute",
        "query.sql",
        "SELECT outcome, COUNT(*) FROM alert_events WHERE COUNT(*) > 1 GROUP BY outcome;",
    );
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(
        got[0].ends_with("aggregates go in HAVING, not WHERE"),
        "{got:?}"
    );
    for sql in [
        "SELECT outcome, SUM(COUNT(*)) FROM alert_events GROUP BY outcome;",
        "-- where?\nSELECT outcome, SUM(COUNT(*)) FROM alert_events GROUP BY outcome;",
    ] {
        let got = fails("case-1", "rows", "the-mute", "query.sql", sql);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("misuse of aggregate"), "{got:?}");
        assert!(!got[0].contains("HAVING"), "{sql}: {got:?}");
    }
}
