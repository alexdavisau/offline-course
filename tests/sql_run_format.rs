#![cfg(feature = "local")]
//! The SQL Run formatter against the `sqlite3` CLI (Plan 2c, Task 3).
//!
//! `tests/fixtures/_sqlrun_golden/<module>/<key>.<starter|solution>.txt` is
//! what `/usr/bin/sqlite3` 3.54.0 printed for every bundled SQL Run on its
//! starter and solution, run as the lessons ran it before the migration:
//! `sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd ".read
//! '<seed>'" [-cmd ".echo on"] < <file>`. The six files of Security
//! practitioner part 3's chapter 14 (`security-practitioner-3/`
//! `asset-inventory`, `triage-findings` and `remediation-queue`) came
//! later, the same way, from `/home/linuxbrew/.linuxbrew/bin/sqlite3`
//! 3.54.1, the CLI on the machine that built them, as were the four of
//! chapter 17 (`access-review-query` and `quarterly-access-audit`), and the
//! SQL module's Content Wave 6 chapters (Changing data onwards), from the
//! same 3.54.1 CLI on Pinky.
//! `_probes/<name>.sql`
//! are edge cases (alignment, reals, blobs, control characters, wide
//! characters, several lines in a value, how the CLI cuts its input into
//! chunks), with the CLI's output in `<name>.txt` and, with `.echo on`,
//! `<name>.echo.txt`.
//! Only successful output is compared: Run's error line is its own
//! (`sql_run_errors_are_the_trainers_own`).

use std::fs;
use std::path::{Path, PathBuf};

use trainer::check::command::ProcessOutput;
use trainer::check::exec::{Exec, NativeExec};
use trainer::check::sqlrun::format_column_mode;
use trainer::check::{run_button, CheckContext};
use trainer::module::{load_module, Lesson, Module, RunSpec};

const GOLDEN: &str = "tests/fixtures/_sqlrun_golden";

fn golden(path: &Path) -> String {
    String::from_utf8_lossy(&fs::read(path).unwrap()).into_owned()
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn work_copy(m: &Module, l: &Lesson, solution: bool) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    for name in &l.editable {
        if l.dir.join(name).is_file() {
            fs::copy(l.dir.join(name), d.path().join(name)).unwrap();
        }
    }
    if solution {
        let sol = m
            .root
            .join("solutions")
            .join(&l.chapter_dir)
            .join(&l.lesson_dir);
        copy_dir(&sol, d.path());
    }
    d
}

fn run(m: &Module, l: &Lesson, spec: &RunSpec, work: &Path) -> ProcessOutput {
    let abs = |p: &Path| std::path::absolute(p).unwrap();
    let (module_dir, lesson_dir, work_dir) = (abs(&m.root), abs(&l.dir), abs(work));
    let ctx = CheckContext {
        module_dir: &module_dir,
        lesson_dir: &lesson_dir,
        work_dir: &work_dir,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: &NativeExec,
    };
    run_button(spec, &ctx).unwrap()
}

#[test]
fn sql_run_matches_sqlite3_cli() {
    let mut compared = 0;
    let mut mismatches = Vec::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir("modules")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").is_file())
        .collect();
    dirs.sort();
    for dir in dirs {
        let m = load_module(&dir).unwrap();
        for l in m.lessons() {
            let Some(spec) = l.run.as_ref().filter(|r| r.sql.is_some()) else {
                continue;
            };
            for kind in ["starter", "solution"] {
                let want = Path::new(GOLDEN)
                    .join(&m.id)
                    .join(format!("{}.{kind}.txt", l.key));
                assert!(want.is_file(), "no golden file {}", want.display());
                let work = work_copy(&m, l, kind == "solution");
                let got = run(&m, l, spec, work.path());
                assert_eq!(got.exit_code, Some(0), "{} {kind}: {got:?}", l.key);
                assert_eq!(got.stderr, "", "{} {kind}", l.key);
                if got.stdout != golden(&want) {
                    mismatches.push(format!(
                        "{}/{} {kind}:\n--- sqlite3\n{}\n--- Run\n{}",
                        m.id,
                        l.key,
                        golden(&want),
                        got.stdout
                    ));
                }
                compared += 1;
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    // 86 SQL Runs (sql 69, case 12, Security practitioner part 3 5), each on
    // its starter and solution.
    assert_eq!(compared, 172);
    let files = fs::read_dir(GOLDEN)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir() && !p.ends_with("_probes"))
        .map(|p| fs::read_dir(p).unwrap().count())
        .sum::<usize>();
    assert_eq!(files, compared, "every golden file is compared");
}

/// A context whose module, lesson and working copy are all `dir`.
fn ctx(dir: &Path) -> CheckContext<'_> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: &NativeExec,
    }
}

fn probe(script: &str, echo: bool) -> String {
    let d = tempfile::tempdir().unwrap();
    let ctx = ctx(d.path());
    let out = NativeExec.sql_run(&ctx, "", script, echo, 5).unwrap();
    assert_eq!(out.error, None);
    format_column_mode(&out)
}

#[test]
fn sql_run_probes_match_sqlite3_cli() {
    let dir = Path::new(GOLDEN).join("_probes");
    let mut n = 0;
    for name in ["basics", "text", "chunks"] {
        let script = fs::read_to_string(dir.join(format!("{name}.sql"))).unwrap();
        assert_eq!(
            probe(&script, false),
            golden(&dir.join(format!("{name}.txt"))),
            "{name}"
        );
        assert_eq!(
            probe(&script, true),
            golden(&dir.join(format!("{name}.echo.txt"))),
            "{name} with echo"
        );
        n += 2;
    }
    assert_eq!(n, 6);
}

fn run_script(script: &str, echo: bool) -> ProcessOutput {
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("seed.sql"),
        "CREATE TABLE t(a); INSERT INTO t VALUES (1),(2);",
    )
    .unwrap();
    fs::write(d.path().join("query.sql"), script).unwrap();
    let spec: RunSpec = toml::from_str(&format!(
        "sql = \"query.sql\"\nseed = \"seed.sql\"\necho = {echo}\n"
    ))
    .unwrap();
    let ctx = ctx(d.path());
    run_button(&spec, &ctx).unwrap()
}

#[test]
fn sql_run_errors_are_the_trainers_own() {
    let o = run_script("SELECT a FROM t;\nSELEC oops;\nSELECT 3;\n", false);
    assert_eq!(o.stdout, "a\n-\n1\n2\n");
    assert_eq!(
        o.stderr,
        "Error in statement 2: near \"SELEC\": syntax error\n"
    );
    assert_eq!(o.exit_code, Some(1));
    assert!(!o.timed_out);

    // Echo shows the chunk that failed, then stops.
    let o = run_script("SELECT 1 AS x; SELECT nope FROM t;\nSELECT 3;\n", true);
    assert_eq!(o.stdout, "SELECT 1 AS x; SELECT nope FROM t;\nx\n-\n1\n");
    assert_eq!(o.stderr, "Error in statement 2: no such column: nope\n");

    let o = run_script(".tables\nSELECT 1;\n", false);
    assert_eq!(
        o.stderr,
        "Error in statement 1: .tables is a sqlite3 command, not SQL — Run takes SQL only\n"
    );

    // A blank or comment-only file prints nothing, as the CLI does.
    let o = run_script("-- write your query here\n", false);
    assert_eq!(
        (o.stdout.as_str(), o.stderr.as_str(), o.exit_code),
        ("", "", Some(0))
    );

    let o = run_script(
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c LIMIT 10001) SELECT x FROM c;",
        false,
    );
    assert_eq!(o.stdout, "");
    assert_eq!(
        o.stderr,
        "Error in statement 1: your query returned more than 10,000 rows — is a join missing its ON?\n"
    );
}

#[test]
fn sql_run_missing_file_is_the_learners_to_fix() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("seed.sql"), "").unwrap();
    let spec: RunSpec = toml::from_str("sql = \"query.sql\"\nseed = \"seed.sql\"\n").unwrap();
    let ctx = ctx(d.path());
    let o = run_button(&spec, &ctx).unwrap();
    assert_eq!(o.stderr, "query.sql doesn't exist yet\n");
    assert_eq!(o.exit_code, Some(1));
}

#[test]
fn sql_run_stops_at_its_timeout() {
    let d = tempfile::tempdir().unwrap();
    let ctx = ctx(d.path());
    let endless =
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c) SELECT count(*) FROM c;";
    let t = std::time::Instant::now();
    let out = NativeExec.sql_run(&ctx, "", endless, false, 1).unwrap();
    assert!(
        t.elapsed() < std::time::Duration::from_secs(3),
        "{:?}",
        t.elapsed()
    );
    let e = out.error.clone().expect("stopped");
    assert!(e.timed_out);
    assert_eq!(e.statement, 1);
    assert!(
        e.message.starts_with("it took longer than 1 s"),
        "{}",
        e.message
    );
    let p = trainer::check::sqlrun::to_process_output(&out);
    assert!(p.timed_out);
    assert_eq!(p.exit_code, None);
}

/// A known difference (AUTHORING §6): a real that 15 significant digits
/// don't round-trip. The 3.54 CLI prints SQLite 3.54's own 17-digit text;
/// the local app's SQLite (rusqlite's bundled 3.46.0) prints 15 digits, as
/// that version's `CAST(x AS TEXT)` does. Lessons round such values
/// (`ROUND`, `printf`), and no bundled Run shows one.
#[test]
fn reals_needing_17_digits_are_a_known_difference() {
    let d = tempfile::tempdir().unwrap();
    let out = NativeExec
        .sql_run(
            &ctx(d.path()),
            "",
            "SELECT 123456789012345.678 AS big, 1.0/3 AS third, 0.1+0.2 AS sum;",
            false,
            5,
        )
        .unwrap();
    let cli = concat!(
        "       big                 third                 sum\n",
        "------------------  -------------------  -------------------\n",
        "123456789012345.67  0.33333333333333332  0.30000000000000004\n",
    );
    let run = concat!(
        "       big               third        sum\n",
        "-----------------  -----------------  ---\n",
        "123456789012346.0  0.333333333333333  0.3\n",
    );
    assert_eq!(format_column_mode(&out), run);
    assert_ne!(run, cli);
}

// Plan 2c Task 4 (review M2 of Task 3): Run reads the working copy without
// following a link, so a Run file behind a symbolic link is refused, for
// SQL and for Python, before anything runs.
#[cfg(unix)]
#[test]
fn run_files_behind_a_link_are_refused() {
    use std::os::unix::fs::symlink;
    let d = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    fs::write(d.path().join("seed.sql"), "").unwrap();
    fs::write(elsewhere.path().join("secret.sql"), "SELECT 'leaked';").unwrap();
    fs::write(elsewhere.path().join("secret.py"), "print('leaked')").unwrap();
    symlink(
        elsewhere.path().join("secret.sql"),
        d.path().join("query.sql"),
    )
    .unwrap();
    symlink(elsewhere.path().join("secret.py"), d.path().join("main.py")).unwrap();
    fs::create_dir(d.path().join("sub")).unwrap();
    symlink(elsewhere.path(), d.path().join("sub/linked")).unwrap();
    let ctx = ctx(d.path());
    for (spec, file) in [
        ("sql = \"query.sql\"\nseed = \"seed.sql\"\n", "query.sql"),
        ("python = \"main.py\"\n", "main.py"),
        (
            "python = \"sub/linked/secret.py\"\n",
            "sub/linked/secret.py",
        ),
    ] {
        let spec: RunSpec = toml::from_str(spec).unwrap();
        let o = run_button(&spec, &ctx).unwrap();
        assert!(!o.stdout.contains("leaked"), "{file}: {o:?}");
        assert_eq!(
            o.stderr,
            format!("{file} passes through a symbolic link\n"),
            "{o:?}"
        );
        assert_eq!(o.exit_code, Some(1), "{o:?}");
    }
}

// Plan 2c Task 4 (review M5 of Task 3): a seed that runs into the Run's
// deadline is a timed-out Run, as the learner's own query would be, not an
// internal error.
#[test]
fn a_seed_that_hits_the_deadline_is_a_timed_out_run() {
    let d = tempfile::tempdir().unwrap();
    fs::write(
        d.path().join("seed.sql"),
        "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM c) SELECT count(*) FROM c;",
    )
    .unwrap();
    fs::write(d.path().join("query.sql"), "SELECT 1;").unwrap();
    let spec: RunSpec =
        toml::from_str("sql = \"query.sql\"\nseed = \"seed.sql\"\ntimeout_secs = 1\n").unwrap();
    let ctx = ctx(d.path());
    let t = std::time::Instant::now();
    let o = run_button(&spec, &ctx).expect("a Run result, not an error");
    assert!(
        t.elapsed() < std::time::Duration::from_secs(3),
        "{:?}",
        t.elapsed()
    );
    assert!(o.timed_out, "{o:?}");
    assert_eq!(o.exit_code, None, "{o:?}");
    assert_eq!(o.stdout, "");
    assert_eq!(
        o.stderr, "the lesson's data took longer than 1 s to load\n",
        "{o:?}"
    );
}
