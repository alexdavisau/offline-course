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
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use serde_json::Value;
use trainer::check::command::ProcessOutput;
use trainer::check::exec::{Exec, SqlFailure, SqlResult};
use trainer::check::sql::TOO_MANY_ROWS;
use trainer::check::{run_button, CheckContext, CheckOutcome, CheckSpec};
use trainer::module::{load_module, Lesson, Module, RunForm};
use trainer::sandbox::{LessonInputs, Sandbox, SandboxConfig, SandboxExec, BUSY_MESSAGE};
use trainer::validate::{run_in_with, with_context_exec};

#[path = "support/runtime.rs"]
mod support;
use support::{require_sqlite, runtime_dir};

fn dev_cfg(scratch: &Path) -> SandboxConfig {
    let mut cfg = SandboxConfig::new(runtime_dir(), scratch);
    cfg.dev_scratch = true;
    cfg
}

fn rt() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    })
}

struct Shared {
    sandbox: Arc<Sandbox>,
    _scratch: tempfile::TempDir,
}

/// The sandbox the tests share: the plan's defaults (4 slots).
fn shared() -> &'static Arc<Sandbox> {
    static S: OnceLock<Shared> = OnceLock::new();
    &S.get_or_init(|| {
        let scratch = tempfile::tempdir().unwrap();
        let sandbox = Sandbox::new(dev_cfg(scratch.path())).unwrap();
        Shared {
            sandbox,
            _scratch: scratch,
        }
    })
    .sandbox
}

fn modules() -> Vec<Module> {
    let mut dirs: Vec<PathBuf> = fs::read_dir("modules")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").is_file())
        .collect();
    dirs.sort();
    dirs.iter().map(|d| load_module(d).unwrap()).collect()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else if e.file_name() != ".removed" {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

type Files = Vec<(String, Vec<u8>)>;

/// The learner's files at the start: the lesson's editable starters.
fn starter(l: &Lesson) -> Files {
    l.editable
        .iter()
        .filter_map(|n| fs::read(l.dir.join(n)).ok().map(|b| (n.clone(), b)))
        .collect()
}

/// The learner's files once the lesson is done: the starters overlaid by
/// the solution folder, less what its `.removed` lists.
fn solution(m: &Module, l: &Lesson) -> Files {
    let d = tempfile::tempdir().unwrap();
    for (n, b) in starter(l) {
        fs::write(d.path().join(n), b).unwrap();
    }
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    copy_dir(&sol, d.path());
    if let Ok(text) = fs::read_to_string(sol.join(".removed")) {
        for line in text.lines().map(str::trim) {
            if !line.is_empty() && !line.starts_with('#') {
                let _ = fs::remove_file(d.path().join(line));
            }
        }
    }
    l.editable
        .iter()
        .filter_map(|n| fs::read(d.path().join(n)).ok().map(|b| (n.clone(), b)))
        .collect()
}

fn exec_for(m: &Module, l: &Lesson, work: Files) -> SandboxExec {
    SandboxExec::new(shared().clone(), LessonInputs::new(m, l, work).unwrap())
}

/// The lesson's check through the sandbox, as the server runs it: on a
/// blocking thread, with the lesson folder standing in as the work dir.
fn sandbox_check(m: &Module, l: &Lesson, work: Files) -> CheckOutcome {
    let exec = exec_for(m, l, work);
    let _rt = rt().enter();
    run_in_with(m, l, &l.dir, None, Some(&[]), &exec)
}

/// The lesson's Run through the sandbox.
fn sandbox_run(m: &Module, l: &Lesson, work: Files) -> Result<ProcessOutput, String> {
    let exec = exec_for(m, l, work);
    let spec = l.run.as_ref().expect("the lesson has a Run");
    let _rt = rt().enter();
    with_context_exec(m, l, &l.dir, None, None, &exec, |ctx| run_button(spec, ctx)).unwrap()
}

/// A real working copy holding `work`.
#[cfg(feature = "local")]
fn work_dir(work: &[(String, Vec<u8>)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for (n, b) in work {
        let p = d.path().join(n);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }
    d
}

/// The same check, natively, on a real working copy.
#[cfg(feature = "local")]
fn native_check(m: &Module, l: &Lesson, work: &[(String, Vec<u8>)]) -> CheckOutcome {
    let d = work_dir(work);
    trainer::validate::check_lesson(&m.root, &l.key, d.path(), None).unwrap()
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

/// Runs `f` over `items` on 4 threads (the sandbox's slots), in order.
fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = Mutex::new(0usize);
    let out: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some(item) = items.get(i) else { break };
                let r = f(item);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut out = out.into_inner().unwrap();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

fn has_sql_rows(spec: &CheckSpec) -> bool {
    match spec {
        CheckSpec::SqlRows { .. } => true,
        CheckSpec::Criteria { items } => items.iter().any(|i| has_sql_rows(&i.check)),
        _ => false,
    }
}

/// The `python` checks' scripts in a lesson's check, criteria goals included.
fn scripts(spec: &CheckSpec) -> Vec<&str> {
    match spec {
        CheckSpec::Python { script, .. } => vec![script.as_str()],
        CheckSpec::Criteria { items } => items.iter().flat_map(|i| scripts(&i.check)).collect(),
        _ => vec![],
    }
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
    assert_eq!(lessons.len(), 42, "the sql_rows lessons");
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
    assert_eq!(lessons.len(), 17, "the sqlcheck lessons");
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

#[test]
fn cell_encoding_is_exact() {
    require_sqlite("cell_encoding_is_exact");
    let query = "SELECT 0.1, 1e21, -0.0, 1e999, CAST(x'ff41' AS TEXT), x'00ff', NULL, \
                 '0800', '20.0', 1.0/3, 0.1+0.2, 9223372036854775807, -7, 'héllo'";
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
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        rows: vec![vec![
            "0.1",
            "1000000000000000000000",
            "-0",
            "inf",
            "\u{fffd}A",
            "<blob>",
            "NULL",
            "0800",
            "20",
            "0.3333333333333333",
            "0.30000000000000004",
            "9223372036854775807",
            "-7",
            "héllo",
        ]
        .into_iter()
        .map(String::from)
        .collect()],
    };
    let got = sandbox_rows("", query).unwrap();
    assert_eq!(got, want);
    #[cfg(feature = "local")]
    assert_eq!(native_rows("", query).unwrap(), got);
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
        assert_eq!(next.rows, [["42"]], "after {what}");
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
/// snapshot `tests/fixtures/verdicts_2c.json` (Task 3).
fn snapshot_run(id: &str, input: &str) -> ProcessOutput {
    let text = fs::read_to_string("tests/fixtures/verdicts_2c.json").unwrap();
    let all: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(all[id][input]["run"].clone())
        .unwrap_or_else(|e| panic!("{id} {input}: {e}"))
}

#[test]
fn sql_run_in_sandbox() {
    require_sqlite("sql_run_in_sandbox");
    let ms = modules();
    let lessons = lessons_where(&ms, has_sql_run);
    assert_eq!(lessons.len(), 68, "the SQL Run lessons");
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
                let was = snapshot_run(&id, input);
                if was.exit_code == Some(0) && was != o {
                    p.push(format!(
                        "{id}: the {input}'s Run differs from the snapshot\n  was     {was:?}\n  sandbox {o:?}"
                    ));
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
    assert_eq!(rows.rows, [["0.3333333333333333"]]);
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
            [["0.333333333333333"]]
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
