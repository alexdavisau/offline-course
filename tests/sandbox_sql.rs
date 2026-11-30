//! Plan 2c Task 5: `sql_rows` checks, `sqlcheck` checks and SQL Run through
//! the server's sandbox, where SQLite runs inside our CPython WASI runtime
//! (`src/sandbox/sqlrun.py`).
//!
//! These need our recorded runtime (`tests/support/runtime.rs` has the
//! rule), and every test needs its `_sqlite3`: the interim runtime fails
//! them all, naming the test.
//!
//! As in `tests/sandbox_checks.rs`, each run gets the learner's files as
//! the server has them (bytes), and the context's `work_dir` is the lesson
//! folder, which holds the starters: a check that read the host's folder
//! instead of the learner's files would grade the starter. Where the build
//! has the local app (`feature = "local"`), every verdict and every Run
//! output is also compared with the native one.
#![cfg(feature = "sandbox")]

use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use trainer::check::command::ProcessOutput;
use trainer::check::exec::{Exec, SqlFailure, SqlResult, SqlValue};
use trainer::check::sql::TOO_MANY_ROWS;
#[cfg(feature = "local")]
use trainer::check::CheckOutcome;
use trainer::check::{run_button, CheckContext, CheckSpec};
use trainer::module::{Lesson, Module, RunForm};
use trainer::sandbox::{LessonInputs, Sandbox, SandboxExec, BUSY_MESSAGE};
use trainer::validate::with_context_exec;

#[path = "support/runtime.rs"]
mod support;
use support::require_sqlite;

#[path = "support/lessons.rs"]
mod lessons;
use lessons::{
    dev_cfg, has_sql_rows, modules, par, rt, sandbox_check, scripts, shared, solution, starter,
    Files,
};
#[cfg(feature = "local")]
use lessons::{native_check, work_dir};

fn exec_for(m: &Module, l: &Lesson, work: Files) -> SandboxExec {
    SandboxExec::new(shared().clone(), LessonInputs::new(m, l, work).unwrap())
}

/// The lesson's Run through the sandbox.
fn sandbox_run(m: &Module, l: &Lesson, work: Files) -> Result<ProcessOutput, String> {
    let exec = exec_for(m, l, work);
    let spec = l.run.as_ref().expect("the lesson has a Run");
    let _rt = rt().enter();
    with_context_exec(m, l, &l.dir, None, None, &exec, |ctx| run_button(spec, ctx)).unwrap()
}

/// The same Run, natively, on a real working copy.
#[cfg(feature = "local")]
fn native_run(m: &Module, l: &Lesson, work: &[(String, Vec<u8>)]) -> Result<ProcessOutput, String> {
    let d = work_dir(work);
    let spec = l.run.as_ref().expect("the lesson has a Run");
    let exec = trainer::check::exec::NativeExec;
    with_context_exec(m, l, d.path(), None, None, &exec, |ctx| {
        run_button(spec, ctx)
    })
    .unwrap()
}

fn uses_sqlcheck(l: &Lesson) -> bool {
    scripts(&l.check)
        .iter()
        .any(|s| fs::read_to_string(l.dir.join(s)).is_ok_and(|t| t.contains("import sqlcheck")))
}

fn has_sql_run(l: &Lesson) -> bool {
    matches!(
        l.run.as_ref().and_then(|r| r.form()),
        Some(RunForm::Sql { .. })
    )
}

/// Every bundled lesson for which `keep` holds.
fn lessons_where(ms: &[Module], keep: impl Fn(&Lesson) -> bool) -> Vec<(&Module, &Lesson)> {
    ms.iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| keep(l))
        .collect()
}

/// A check's verdict as a comparable value: pass, messages and every goal.
#[cfg(feature = "local")]
fn verdict(o: &CheckOutcome) -> Value {
    serde_json::to_value(o).unwrap()
}

#[test]
fn sql_rows_lessons_in_sandbox() {
    require_sqlite("sql_rows_lessons_in_sandbox");
    let ms = modules();
    let lessons = lessons_where(&ms, |l| has_sql_rows(&l.check));
    assert_eq!(lessons.len(), 51, "the sql_rows lessons");
    let problems: Vec<String> = par(&lessons, |(m, l)| {
        let mut p = Vec::new();
        let id = m.lesson_id(l);
        for (input, work, should_pass) in [
            ("solution", solution(m, l), true),
            ("starter", starter(l), false),
        ] {
            let o = sandbox_check(m, l, work.clone());
            if o.passed != should_pass {
                p.push(format!("{id}: the {input} gave {o:?}"));
            }
            #[cfg(feature = "local")]
            {
                let native = native_check(m, l, &work);
                if verdict(&native) != verdict(&o) {
                    p.push(format!(
                        "{id}: the {input} reads differently\n  native  {native:?}\n  sandbox {o:?}"
                    ));
                }
            }
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn sqlcheck_lessons_in_sandbox() {
    require_sqlite("sqlcheck_lessons_in_sandbox");
    let ms = modules();
    let lessons = lessons_where(&ms, uses_sqlcheck);
    assert_eq!(lessons.len(), 29, "the sqlcheck lessons");
    let problems: Vec<String> = par(&lessons, |(m, l)| {
        let mut p = Vec::new();
        let id = m.lesson_id(l);
        let sol = sandbox_check(m, l, solution(m, l));
        // Per goal: a project's every goal passes on its solution.
        let failed_goals: Vec<&str> = sol
            .criteria
            .iter()
            .flatten()
            .filter(|g| !g.passed)
            .map(|g| g.name.as_str())
            .collect();
        if !sol.passed || !failed_goals.is_empty() {
            p.push(format!("{id}: the solution failed {failed_goals:?}: {sol:?}"));
        }
        let start = sandbox_check(m, l, starter(l));
        if start.passed {
            p.push(format!("{id}: the starter passed"));
        }
        #[cfg(feature = "local")]
        for (input, work, o) in [
            ("solution", solution(m, l), &sol),
            ("starter", starter(l), &start),
        ] {
            let native = native_check(m, l, &work);
            if verdict(&native) != verdict(o) {
                p.push(format!(
                    "{id}: the {input}'s goals read differently\n  native  {native:?}\n  sandbox {o:?}"
                ));
            }
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A context for calling an executor directly; nothing in it is read.
fn with_ctx<R>(exec: &dyn Exec, f: impl FnOnce(&CheckContext) -> R) -> R {
    let here = Path::new(".");
    let _rt = rt().enter();
    f(&CheckContext {
        module_dir: here,
        lesson_dir: here,
        work_dir: here,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec,
    })
}

/// An executor for SQL alone: no lesson's files.
fn bare_exec() -> SandboxExec {
    let m = modules().into_iter().find(|m| m.id == "sql").unwrap();
    let l = m.lessons().next().unwrap();
    exec_for(&m, l, Vec::new())
}

fn sandbox_rows(seed: &str, query: &str) -> Result<SqlResult, SqlFailure> {
    let exec = bare_exec();
    with_ctx(&exec, |ctx| exec.sql(ctx, seed, query))
}

#[cfg(feature = "local")]
fn native_rows(seed: &str, query: &str) -> Result<SqlResult, SqlFailure> {
    let exec = trainer::check::exec::NativeExec;
    with_ctx(&exec, |ctx| exec.sql(ctx, seed, query))
}

fn sandbox_script(seed: &str, script: &str, echo: bool, secs: u64) -> Result<String, String> {
    let exec = bare_exec();
    with_ctx(&exec, |ctx| exec.sql_run(ctx, seed, script, echo, secs))
        .map(|o| trainer::check::sqlrun::format_column_mode(&o))
}

#[cfg(feature = "local")]
fn native_script(seed: &str, script: &str, echo: bool, secs: u64) -> Result<String, String> {
    let exec = trainer::check::exec::NativeExec;
    with_ctx(&exec, |ctx| exec.sql_run(ctx, seed, script, echo, secs))
        .map(|o| trainer::check::sqlrun::format_column_mode(&o))
}

/// Rows of plain scalar cells, as `SqlResult` holds them.
fn scalars<const N: usize>(rows: &[[&str; N]]) -> Vec<Vec<SqlValue>> {
    rows.iter()
        .map(|r| r.iter().map(|c| SqlValue::Scalar(c.to_string())).collect())
        .collect()
}

/// R4: a cell comes back typed. A blob is its bytes and NULL is `Null`;
/// everything else is the text it is compared by, exactly as natively.
#[test]
fn cell_encoding_is_exact() {
    require_sqlite("cell_encoding_is_exact");
    let query = "SELECT 0.1, 1e21, -0.0, 1e999, CAST(x'ff41' AS TEXT), x'00ff', NULL, \
                 '0800', '20.0', 1.0/3, 0.1+0.2, 9223372036854775807, -7, 'héllo', 'NULL', \
                 x'', '<blob>'";
    let sc = |s: &str| SqlValue::Scalar(s.to_string());
    let want = SqlResult {
        columns: vec![
            "0.1",
            "1e21",
            "-0.0",
            "1e999",
            "CAST(x'ff41' AS TEXT)",
            "x'00ff'",
            "NULL",
            "'0800'",
            "'20.0'",
            "1.0/3",
            "0.1+0.2",
            "9223372036854775807",
            "-7",
            "'héllo'",
            "'NULL'",
            "x''",
            "'<blob>'",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        rows: vec![vec![
            sc("0.1"),
            sc("1000000000000000000000"),
            sc("-0"),
            sc("inf"),
            sc("\u{fffd}A"),
            SqlValue::Blob(vec![0, 255]),
            SqlValue::Null,
            sc("0800"),
            sc("20"),
            sc("0.3333333333333333"),
            sc("0.30000000000000004"),
            sc("9223372036854775807"),
            sc("-7"),
            sc("héllo"),
            sc("NULL"),
            SqlValue::Blob(Vec::new()),
            sc("<blob>"),
        ]],
    };
    let got = sandbox_rows("", query).unwrap();
    assert_eq!(got, want);
    #[cfg(feature = "local")]
    assert_eq!(native_rows("", query).unwrap(), got);
}

#[path = "support/r4_cases.rs"]
mod r4_cases;

/// R4 in the sandbox: the probe list gives the same typed `SqlResult` in
/// both engines, Review Focus 5 holds here too (the cell the sandbox sends
/// back against `expected_value`, which is the comparison `sql_rows`
/// makes), and the bundled `02-is-null` lesson's text 'NULL' answers fail
/// with the nudge, as natively.
#[test]
fn typed_cells_match_native() {
    require_sqlite("typed_cells_match_native");
    use trainer::check::sql::{expected_value, TEXT_NULL_NUDGE};
    for (name, q) in r4_cases::PROBE {
        let got = sandbox_rows("", q).unwrap();
        assert_eq!(got.rows.len(), 1, "{name}");
        #[cfg(feature = "local")]
        assert_eq!(native_rows("", q).unwrap(), got, "{name}");
    }
    let mut wrong = Vec::new();
    for (sql, cell, want) in r4_cases::TOLERANCES {
        let got = sandbox_rows("", sql).unwrap();
        let expected = expected_value(&r4_cases::toml_cell(cell)).unwrap();
        if (got.rows == [vec![expected]]) != *want {
            wrong.push(format!("{sql} vs {cell}: {:?}", got.rows));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    let zero = sandbox_rows(
        "CREATE TABLE z(r REAL); INSERT INTO z VALUES (-0.0);",
        "SELECT r FROM z",
    );
    assert_eq!(zero.unwrap().rows, scalars(&[["0"]]));

    let m = modules().into_iter().find(|m| m.id == "sql").unwrap();
    let l = m.lessons().find(|l| l.lesson_dir == "02-is-null").unwrap();
    let query = |q: &str| vec![("query.sql".to_string(), q.as_bytes().to_vec())];
    let o = sandbox_check(&m, l, solution(&m, l));
    assert!(o.passed, "{:?}", o.failures);
    for q in [
        "SELECT name, COALESCE(suburb,'NULL') FROM customers WHERE suburb <> 'Newtown' OR suburb IS NULL;",
        "SELECT name, IFNULL(suburb, 'NULL') FROM customers WHERE IFNULL(suburb, '') <> 'Newtown';",
    ] {
        let o = sandbox_check(&m, l, query(q));
        assert!(!o.passed, "{q}");
        assert_eq!(o.failures.last().map(String::as_str), Some(TEXT_NULL_NUDGE), "{q}");
        assert!(o.failures.iter().any(|f| f == "unexpected row (Grace Kim, 'NULL')"));
        #[cfg(feature = "local")]
        assert_eq!(native_check(&m, l, &query(q)).failures, o.failures, "{q}");
    }
}

/// Each way out of the in-memory database is refused or stopped, and the
/// sandbox runs the next query as before.
#[test]
fn escape_sql() {
    require_sqlite("escape_sql");
    let attach_refused = SqlFailure::Query("too many attached databases - max 0".into());
    let cases: [(&str, &str, Option<SqlFailure>); 5] = [
        (
            "ATTACH",
            "ATTACH '/data/progress.db' AS p",
            Some(attach_refused.clone()),
        ),
        ("VACUUM INTO", "VACUUM INTO '/work/x'", Some(attach_refused)),
        (
            "load_extension",
            "SELECT load_extension('x')",
            Some(SqlFailure::Query("no such function: load_extension".into())),
        ),
        (
            "temp_store_directory",
            "PRAGMA temp_store_directory = '/data'",
            Some(SqlFailure::Query("not a writable directory".into())),
        ),
        (
            "a sort over 10^8 rows",
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 100000000) \
             SELECT i FROM n ORDER BY i DESC LIMIT 1",
            None,
        ),
    ];
    for (what, query, want) in cases {
        let got = sandbox_rows("", query);
        match want {
            Some(w) => assert_eq!(got, Err(w), "{what}"),
            // Stopped by the deadline, or by the run's space or memory cap.
            None => match got {
                Err(SqlFailure::TooLong) => {}
                Err(SqlFailure::Unavailable(m)) if m.starts_with("the server couldn't run") => {}
                other => panic!("{what} wasn't stopped: {other:?}"),
            },
        }
        let next = sandbox_rows("", "SELECT 42").unwrap();
        assert_eq!(next.rows, scalars(&[["42"]]), "after {what}");
    }
    assert!(!Path::new("/work/x").exists());
    // Run is hardened the same way.
    let out = sandbox_script("", "ATTACH '/data/progress.db' AS p;\n", false, 5).unwrap();
    assert_eq!(
        out,
        "Error in statement 1: too many attached databases - max 0\n"
    );
}

/// What a learner's `.sql` file looks like with one mistake: the first
/// whole number in a non-comment line, plus one.
fn bump_number(text: &str) -> Option<String> {
    let re = regex::Regex::new(r"\b\d+\b").unwrap();
    let mut out = String::new();
    let mut done = false;
    for line in text.split_inclusive('\n') {
        if !done && !line.trim_start().starts_with("--") {
            if let Some(m) = re.find(line) {
                let n: u64 = m.as_str().parse().ok()?;
                out.push_str(&line[..m.start()]);
                out.push_str(&(n + 1).to_string());
                out.push_str(&line[m.end()..]);
                done = true;
                continue;
            }
        }
        out.push_str(line);
    }
    done.then_some(out)
}

/// The learner's files with `file` changed by `f`.
fn with_file(work: &[(String, Vec<u8>)], file: &str, f: impl Fn(&str) -> String) -> Files {
    work.iter()
        .map(|(n, b)| {
            let b = if n == file {
                f(&String::from_utf8_lossy(b)).into_bytes()
            } else {
                b.clone()
            };
            (n.clone(), b)
        })
        .collect()
}

/// What the native app's Run showed for this lesson, from the verdict
/// snapshot `tests/fixtures/verdicts_2c.json` (Task 3), or `None` for a
/// lesson written after the migration, which has no snapshot (its Run is
/// compared with its golden file instead, `golden_run`).
fn snapshot_run(id: &str, input: &str) -> Option<ProcessOutput> {
    let text = fs::read_to_string("tests/fixtures/verdicts_2c.json").unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    let run = all.get(id)?.get(input)?.get("run")?.clone();
    Some(serde_json::from_value(run).unwrap_or_else(|e| panic!("{id} {input}: {e}")))
}

/// The SQL Run lessons written after the migration, so absent from the
/// snapshot: Security practitioner part 3's chapters 14 and 17, and SQL's
/// chapters from Content Wave 6 (Changing data onwards). Their Run must
/// succeed, and is compared with the `sqlite3` CLI's output in their golden
/// file instead, the same output the snapshot holds for the others.
const AFTER_SNAPSHOT: [&str; 21] = [
    "security-practitioner-3/asset-inventory",
    "security-practitioner-3/triage-findings",
    "security-practitioner-3/remediation-queue",
    "security-practitioner-3/access-review-query",
    "security-practitioner-3/quarterly-access-audit",
    // SQL: Changing data.
    "sql/create-table",
    "sql/constraints",
    "sql/insert",
    "sql/insert-select",
    "sql/update",
    "sql/delete",
    "sql/loyalty-table",
    // SQL: Window functions.
    "sql/row-number",
    "sql/rank",
    "sql/running-total",
    "sql/partition-by",
    "sql/lag-and-lead",
    "sql/daily-trends",
    // SQL: Modelling and performance.
    "sql/views",
    "sql/create-index",
    "sql/reporting-layer",
];

/// The `sqlite3` CLI's output for a lesson in `AFTER_SNAPSHOT`, from
/// `tests/fixtures/_sqlrun_golden/<module>/<key>.<starter|solution>.txt`
/// (`tests/sql_run_format.rs`).
fn golden_run(id: &str, input: &str) -> String {
    let path = format!("tests/fixtures/_sqlrun_golden/{id}.{input}.txt");
    let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn sql_run_in_sandbox() {
    require_sqlite("sql_run_in_sandbox");
    let ms = modules();
    let lessons = lessons_where(&ms, has_sql_run);
    assert_eq!(lessons.len(), 89, "the SQL Run lessons");
    let problems: Vec<String> = par(&lessons, |(m, l)| {
        let mut p = Vec::new();
        let id = m.lesson_id(l);
        let Some(RunForm::Sql { file, .. }) = l.run.as_ref().and_then(|r| r.form()) else {
            unreachable!()
        };
        let sol = solution(m, l);
        let mut inputs = vec![
            ("starter", starter(l)),
            ("solution", sol.clone()),
            (
                "syntax",
                with_file(&sol, file, |t| format!("{t}\nSELEC oops FROM;\n")),
            ),
            ("emptied", with_file(&sol, file, |_| String::new())),
        ];
        if let Some((_, b)) = sol.iter().find(|(n, _)| n == file) {
            if bump_number(&String::from_utf8_lossy(b)).is_some() {
                inputs.push((
                    "number+1",
                    with_file(&sol, file, |t| bump_number(t).unwrap()),
                ));
            }
        }
        for (input, work) in inputs {
            let o = match sandbox_run(m, l, work.clone()) {
                Ok(o) => o,
                Err(e) => {
                    p.push(format!("{id}: the {input}'s Run broke: {e}"));
                    continue;
                }
            };
            if input == "solution" && o.exit_code != Some(0) {
                p.push(format!("{id}: the solution's Run failed: {o:?}"));
            }
            // The snapshot holds the CLI's output, the same on success.
            if matches!(input, "starter" | "solution") {
                match snapshot_run(&id, input) {
                    Some(was) if was.exit_code == Some(0) && was != o => p.push(format!(
                        "{id}: the {input}'s Run differs from the snapshot\n  was     {was:?}\n  sandbox {o:?}"
                    )),
                    Some(_) => {}
                    None if AFTER_SNAPSHOT.contains(&id.as_str()) => {
                        let want = golden_run(&id, input);
                        // Every golden file is a success, so a failing Run
                        // (the starter's; the solution's is caught above)
                        // is a problem, not a skip.
                        if o.exit_code != Some(0) {
                            if input == "starter" {
                                p.push(format!(
                                    "{id}: the starter's Run failed, but its golden file is a success: {o:?}"
                                ));
                            }
                        } else if o.stdout != want {
                            p.push(format!(
                                "{id}: the {input}'s Run differs from its golden file\n  want    {want:?}\n  sandbox {:?}",
                                o.stdout
                            ));
                        }
                    }
                    None => p.push(format!("{id}: no {input} Run in the snapshot")),
                }
            }
            #[cfg(feature = "local")]
            {
                let native = native_run(m, l, &work);
                if native.as_ref() != Ok(&o) {
                    p.push(format!(
                        "{id}: the {input}'s Run differs\n  native  {native:?}\n  sandbox {o:?}"
                    ));
                }
            }
        }
        p
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// SQLite's messages, multi-statement text and parameters read the same in
/// both engines, for a `sql_rows` query and for Run.
#[cfg(feature = "local")]
#[test]
fn sql_messages_match_native() {
    require_sqlite("sql_messages_match_native");
    let seed = "CREATE TABLE t(a INTEGER, b TEXT);\nINSERT INTO t VALUES (1, 'x'), (2, NULL);\n";
    let queries = [
        "SELECT a, b FROM t",
        "SELECT 1; SELECT 2",
        "SELECT 1; garbage",
        ";SELECT a FROM t",
        "-- a note\n;\nSELECT b FROM t;\n-- done\n",
        "SELEC 1",
        "SELECT nope FROM t",
        "SELECT * FROM missing",
        "SELECT ?",
        "SELECT :name",
        "SELECT abs(-9223372036854775807 - 1)",
        "SELECT zeroblob(2000000)",
        "SELECT COUNT(*) FROM t WHERE COUNT(*) > 1",
        "SELECT 'it''s; fine' AS s",
        "CREATE TABLE u(x); SELECT 1",
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10001) SELECT i FROM n",
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10000) SELECT COUNT(*) FROM n",
    ];
    for q in queries {
        assert_eq!(sandbox_rows(seed, q), native_rows(seed, q), "{q:?}");
    }
    assert_eq!(
        sandbox_rows("CREATE TABLE oops(", "SELECT 1"),
        native_rows("CREATE TABLE oops(", "SELECT 1")
    );

    let scripts = [
        "SELECT a, b FROM t;\n",
        "-- first\nSELECT a FROM t;\n\nSELECT b FROM t; SELECT 3;\n",
        "SELECT 1;\nSELEC 2;\nSELECT 3;\n",
        "SELECT 1; SELECT ?;\n",
        ".tables\nSELECT 1;\n",
        "# a hash line\n  SELECT 1\n  ;\n/* tail */\n",
        "BEGIN;\nINSERT INTO t VALUES (3, 'z');\nCOMMIT;\nSELECT COUNT(*) FROM t;\n",
        "CREATE TRIGGER g AFTER INSERT ON t BEGIN SELECT 1; END;\nINSERT INTO t VALUES (4, 'w');\nSELECT a FROM t;\n",
        "SELECT x'414243', CAST(x'ff' AS TEXT), 2.5, 1.0/3, 1e21, -0.0, NULL;\n",
        "SELECT 'a\tb', 'line1\nline2', 'π', '中文';\n",
        "SELECT 1\n",
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10001) SELECT i FROM n;\n",
        "SELECT abs(-9223372036854775807 - 1);\n",
    ];
    for s in scripts {
        for echo in [false, true] {
            assert_eq!(
                sandbox_script(seed, s, echo, 5),
                native_script(seed, s, echo, 5),
                "{s:?} echo={echo}"
            );
        }
    }
    assert_eq!(
        sandbox_script("CREATE TABLE oops(", "SELECT 1;\n", false, 5),
        native_script("CREATE TABLE oops(", "SELECT 1;\n", false, 5)
    );
}

/// R-a: a real that Run shows is formatted as the local app formats it. SQL
/// that turns a real into text itself runs in the sandbox's SQLite 3.54,
/// which gives 17 significant digits where the local app's 3.46 gives 15:
/// the one known difference (AUTHORING §5.4 and §6).
#[test]
fn real_text_known_difference() {
    require_sqlite("real_text_known_difference");
    let shown = sandbox_script("", "SELECT 1.0/3 AS r, 0.1+0.2 AS s;\n", false, 5).unwrap();
    assert!(shown.ends_with("\n0.333333333333333  0.3\n"), "{shown}");
    let cast = "SELECT CAST(1.0/3 AS TEXT) AS t;\n";
    assert_eq!(
        sandbox_script("", cast, false, 5).unwrap(),
        "         t\n-------------------\n0.33333333333333332\n"
    );
    let rows = sandbox_rows("", "SELECT CAST(1.0/3 AS TEXT)").unwrap();
    assert_eq!(rows.rows, scalars(&[["0.3333333333333333"]]));
    #[cfg(feature = "local")]
    {
        assert_eq!(
            native_script("", "SELECT 1.0/3 AS r, 0.1+0.2 AS s;\n", false, 5).unwrap(),
            shown
        );
        assert_eq!(
            native_script("", cast, false, 5).unwrap(),
            "        t\n-----------------\n0.333333333333333\n"
        );
        assert_eq!(
            native_rows("", "SELECT CAST(1.0/3 AS TEXT)").unwrap().rows,
            scalars(&[["0.333333333333333"]])
        );
    }
}

/// R-b: on the server the learner's files come from the store, never from
/// `ctx.work_dir` (there, the lesson folder with its starters).
#[test]
fn server_reads_the_learners_files() {
    require_sqlite("server_reads_the_learners_files");
    let ms = modules();
    let (m, l) = lessons_where(&ms, |l| {
        matches!(l.check, CheckSpec::SqlRows { .. }) && has_sql_run(l)
    })[0];
    let id = m.lesson_id(l);
    let sol = solution(m, l);
    assert_ne!(sol, starter(l), "{id}: the solution is the starter");
    assert!(sandbox_check(m, l, sol).passed, "{id}");
    let CheckSpec::SqlRows { query, .. } = &l.check else {
        unreachable!()
    };
    assert!(l.dir.join(query).is_file(), "{id}: the starter is on disk");
    let o = sandbox_check(m, l, Vec::new());
    assert_eq!(o.failures, [format!("{query} doesn't exist yet")], "{id}");

    let Some(RunForm::Sql { file, .. }) = l.run.as_ref().and_then(|r| r.form()) else {
        unreachable!()
    };
    let mine = vec![(file.to_string(), b"SELECT 'mine' AS whose;\n".to_vec())];
    let o = sandbox_run(m, l, mine).unwrap();
    assert_eq!(o.stdout, "whose\n-----\nmine\n");
    let o = sandbox_run(m, l, Vec::new()).unwrap();
    assert_eq!(o.stderr, format!("{file} doesn't exist yet\n"));
    assert_eq!(o.exit_code, Some(1));
}

#[test]
fn sql_failures_never_pass() {
    require_sqlite("sql_failures_never_pass");
    // A query that never ends, natively and here.
    let endless = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) \
                   SELECT COUNT(*) FROM n";
    assert_eq!(sandbox_rows("", endless), Err(SqlFailure::TooLong));
    let run = sandbox_script("", &format!("SELECT 1;\n{endless};\n"), false, 1).unwrap();
    assert_eq!(
        run,
        "1\n-\n1\nError in statement 2: it took longer than 1 s — does a recursive query never stop?\n"
    );
    // More than 10,000 rows.
    let many = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10001) \
                SELECT i FROM n";
    assert_eq!(sandbox_rows("", many), Err(SqlFailure::TooManyRows));
    let run = sandbox_script("", &format!("{many};\n"), false, 5).unwrap();
    assert_eq!(run, format!("Error in statement 1: {TOO_MANY_ROWS}\n"));
    // A result too large to send back whole: refused, never cut short.
    let wide = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10000) \
                SELECT printf('%.200c', 'x') FROM n";
    match sandbox_rows("", wide) {
        Err(SqlFailure::Unavailable(m)) => assert!(m.contains("too large"), "{m}"),
        other => panic!("a lost result passed through: {other:?}"),
    }
    // A seed that never ends is a timed-out Run, not a broken lesson.
    let run = sandbox_script(&format!("{endless};"), "SELECT 1;\n", false, 1).unwrap();
    assert_eq!(run, "the lesson's data took longer than 1 s to load\n");
    // Every slot is taken for longer than a run waits.
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = dev_cfg(scratch.path());
    cfg.slots = 1;
    cfg.slot_wait = Duration::from_millis(300);
    let one = Sandbox::new(cfg).unwrap();
    let m = modules().into_iter().find(|m| m.id == "sql").unwrap();
    let l = m.lessons().next().unwrap();
    let busy = SandboxExec::new(one.clone(), LessonInputs::new(&m, l, Vec::new()).unwrap());
    let hog = {
        let one = one.clone();
        rt().spawn(async move {
            one.run(trainer::sandbox::Job {
                argv: vec![
                    "python".into(),
                    "-c".into(),
                    "import time; time.sleep(3)".into(),
                ],
                env: Vec::new(),
                mounts: Vec::new(),
                deadline: Duration::from_secs(5),
            })
            .await
        })
    };
    std::thread::sleep(Duration::from_millis(500));
    let got = with_ctx(&busy, |ctx| busy.sql(ctx, "", "SELECT 1"));
    assert_eq!(got, Err(SqlFailure::Unavailable(BUSY_MESSAGE.to_string())));
    let got = with_ctx(&busy, |ctx| busy.sql_run(ctx, "", "SELECT 1;", false, 5));
    assert_eq!(got, Err(BUSY_MESSAGE.to_string()));
    rt().block_on(hog).unwrap().unwrap();
}

/// Fix round 1 (I-1): the seed and query reach SQLite exactly as written,
/// `\r\n` and a lone `\r` included, as they reach the local app's.
#[test]
fn carriage_returns_reach_sqlite_unchanged() {
    require_sqlite("carriage_returns_reach_sqlite_unchanged");
    let query = "SELECT length('a\r\nb') AS n, hex('x\ry') AS h;\r\n";
    let rows = sandbox_rows("", query).unwrap();
    assert_eq!(rows.rows, scalars(&[["4", "780D79"]]));
    let crlf_seed = "CREATE TABLE t(v TEXT);\r\nINSERT INTO t VALUES ('a\r\nb');\r\n";
    let seeded = sandbox_rows(crlf_seed, "SELECT length(v), hex(v) FROM t").unwrap();
    assert_eq!(seeded.rows, scalars(&[["4", "610D0A62"]]));
    let script = "-- note\r\nSELECT length('a\r\nb') AS n;\r\nSELECT hex('x\ry') AS h;\r\n";
    let echoed = sandbox_script(crlf_seed, script, true, 5).unwrap();
    assert!(
        echoed.starts_with("-- note\r\nSELECT length('a\r\nb') AS n;\r\n"),
        "{echoed:?}"
    );
    assert!(echoed.contains("\n4\n"), "{echoed:?}");
    #[cfg(feature = "local")]
    {
        assert_eq!(native_rows("", query).unwrap(), rows);
        assert_eq!(
            native_rows(crlf_seed, "SELECT length(v), hex(v) FROM t").unwrap(),
            seeded
        );
        for echo in [false, true] {
            assert_eq!(
                sandbox_script(crlf_seed, script, echo, 5),
                native_script(crlf_seed, script, echo, 5),
                "echo={echo}"
            );
        }
    }
    // A learner's CRLF file, through a bundled lesson's check and Run.
    let ms = modules();
    let (m, l) = lessons_where(&ms, |l| {
        matches!(l.check, CheckSpec::SqlRows { .. }) && has_sql_run(l)
    })[0];
    let crlf = |work: Files| -> Files {
        work.into_iter()
            .map(|(n, b)| {
                let t = String::from_utf8(b).unwrap().replace('\n', "\r\n");
                (n, t.into_bytes())
            })
            .collect()
    };
    let sol = crlf(solution(m, l));
    let o = sandbox_check(m, l, sol.clone());
    assert!(o.passed, "{o:?}");
    let run = sandbox_run(m, l, sol.clone()).unwrap();
    assert_eq!(run.exit_code, Some(0), "{run:?}");
    #[cfg(feature = "local")]
    {
        assert_eq!(verdict(&native_check(m, l, &sol)), verdict(&o));
        assert_eq!(native_run(m, l, &sol), Ok(run));
    }
}

/// Fix round 1 (M-2): when the sandbox's own deadline stops the runner
/// before the runner's deadline does, Run still names the statement it was
/// in and keeps what it printed before, as natively.
#[test]
fn backstop_timeout_keeps_runs_output() {
    require_sqlite("backstop_timeout_keeps_runs_output");
    // Every run capped at 1 s, which the runner also takes as its own
    // deadline but counts from after the interpreter's start: the
    // sandbox's deadline, counted from the launch, comes first.
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = dev_cfg(scratch.path());
    cfg.max_check_secs = 1;
    cfg.max_run_secs = 1;
    let quick = Sandbox::new(cfg).unwrap();
    let m = modules().into_iter().find(|m| m.id == "sql").unwrap();
    let l = m.lessons().next().unwrap();
    let exec = SandboxExec::new(quick, LessonInputs::new(&m, l, Vec::new()).unwrap());
    let endless = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) \
                   SELECT COUNT(*) FROM n";
    let script = format!("SELECT 1 AS a;\nSELECT 2 AS b;\n{endless};\nSELECT 3;\n");
    let got = with_ctx(&exec, |ctx| exec.sql_run(ctx, "", &script, true, 5))
        .map(|o| trainer::check::sqlrun::format_column_mode(&o))
        .unwrap();
    let want = format!(
        "SELECT 1 AS a;\na\n-\n1\nSELECT 2 AS b;\nb\n-\n2\n{endless};\n\
         Error in statement 3: it took longer than 1 s — does a recursive query never stop?\n"
    );
    assert_eq!(got, want);
    #[cfg(feature = "local")]
    assert_eq!(native_script("", &script, true, 1).unwrap(), want);
    // In the seed, it is the seed's timeout.
    let got = with_ctx(&exec, |ctx| {
        exec.sql_run(ctx, &format!("{endless};"), "SELECT 1;\n", false, 5)
    })
    .map(|o| trainer::check::sqlrun::format_column_mode(&o))
    .unwrap();
    assert_eq!(got, "the lesson's data took longer than 1 s to load\n");
    // A check stopped there is a timed-out query.
    let got = with_ctx(&exec, |ctx| exec.sql(ctx, "", endless));
    assert_eq!(got, Err(SqlFailure::TooLong));
}

/// Fix round 1 (M-1): a file the learner deleted stays deleted on the
/// server, as in a working copy: its starter stands in only for a file
/// they never touched, and a reset brings it back.
#[test]
fn deleted_files_stay_deleted_on_the_server() {
    use trainer::accounts::files::FileStore;
    use trainer::work_store::WorkStore;
    require_sqlite("deleted_files_stay_deleted_on_the_server");
    let db = tempfile::tempdir().unwrap();
    let files = Arc::new(
        FileStore::open(
            &db.path().join("p.db"),
            Arc::new(trainer::accounts::SystemClock),
            "srv",
        )
        .unwrap(),
    );
    let store = WorkStore::Db(files.clone());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let python = modules().into_iter().find(|m| m.id == "python").unwrap();
    let sql = modules().into_iter().find(|m| m.id == "sql").unwrap();
    let py_l = python.lessons().find(|l| l.key == "arithmetic").unwrap();
    let sql_l = sql.lessons().find(|l| has_sql_run(l)).unwrap();
    #[cfg(feature = "local")]
    // A folder path up to its last separator: `/…/`, or `C:\…\` natively on Windows.
    let paths = regex::Regex::new(r"(?:[A-Za-z]:)?[\\/]\S*[\\/]").unwrap();
    for (m, l) in [(&python, py_l), (&sql, sql_l)] {
        let name = l.editable[0].clone();
        let rev = i64::from(l.revision);
        assert_eq!(
            store.work_files("u", m, l).unwrap(),
            starter(l),
            "untouched"
        );
        files
            .put(
                "u",
                &m.id,
                &l.key,
                rev,
                &name,
                "-- mine\n",
                now,
                "dev",
                None,
            )
            .unwrap();
        assert!(files.delete("u", &m.id, &l.key, rev, &name).unwrap());
        let work = store.work_files("u", m, l).unwrap();
        assert!(work.iter().all(|(n, _)| *n != name), "{work:?}");

        let run = sandbox_run(m, l, work.clone()).unwrap();
        assert_eq!(run.stderr, format!("{name} doesn't exist yet\n"));
        assert_eq!(run.exit_code, Some(1));
        let o = sandbox_check(m, l, work.clone());
        assert!(!o.passed, "{o:?}");
        #[cfg(feature = "local")]
        {
            assert_eq!(native_run(m, l, &work), Ok(run));
            // checkkit names the file by its absolute path, which differs
            // (`/work/main.py` in the sandbox): compare the rest.
            let plain =
                |o: &CheckOutcome| paths.replace_all(&verdict(o).to_string(), "/").into_owned();
            assert_eq!(plain(&native_check(m, l, &work)), plain(&o));
        }

        store.reset("u", m, l).unwrap();
        assert_eq!(
            store.work_files("u", m, l).unwrap(),
            starter(l),
            "after reset"
        );
    }
}
