#![cfg(feature = "local")]
//! Plan 2c, Task 3: the verdict snapshot around the migration of the bundled
//! lessons from `sh -c "exec python3 …"` command checks and `python3` /
//! `sqlite3` Run commands to the declarative `python` check and the `[run]
//! python` / `[run] sql` forms.
//!
//! Every bundled lesson whose check runs code, or that has a Run, is run
//! natively on its starter, its solution and a few deterministic mistake
//! variants of the solution. The check outcome (verdict, messages and goals)
//! and the Run output are recorded in `tests/fixtures/verdicts_2c.json`.
//!
//! `VERDICTS_2C_WRITE=1 cargo test --test migration_2c` rewrites the file;
//! without it the test compares against it. The file was written before the
//! migration (commit "test: verdict snapshot before the 2c migration"), when
//! SQL Run still went through the `sqlite3` CLI.
//!
//! Everything must match exactly, with one allowed difference: a SQL Run
//! that the CLI ended with an error. The CLI prints `Parse error …` and
//! carries on with the next chunk; Run prints `Error in statement N: …` and
//! stops. There the Run must still fail, and what it printed before the
//! error must be the start of what the CLI printed.
//!
//! Run output is compared after [`tool_wording`], which removes what only the
//! host's own tools change between versions (Neovim's line endings and
//! chunk-error prefix, pydoc's header line). Check outcomes are compared as
//! they are.
//!
//! Not on Windows: the fixture is the Linux verdicts around a migration that
//! happened on Linux, written from host `python3`, `sh` and coreutils
//! output (LF line ends, `/` paths). Windows verdicts for every bundled
//! lesson are proven by `tests/bundled_modules.rs` (starters fail, solutions
//! pass).
#![cfg(not(windows))]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};
use trainer::check::command::ProcessOutput;
use trainer::check::{run_button, CheckContext};
use trainer::module::{load_module, Lesson, Module};
use trainer::validate::check_lesson;

const FIXTURE: &str = "tests/fixtures/verdicts_2c.json";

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

fn starter(l: &Lesson, work: &Path) {
    for name in &l.editable {
        let src = l.dir.join(name);
        if src.is_file() {
            let dest = work.join(name);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::copy(src, dest).unwrap();
        }
    }
}

fn solution(m: &Module, l: &Lesson, work: &Path) {
    starter(l, work);
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    // A lesson whose task only changes file modes has no solution folder
    // (AUTHORING section 9); those lessons postdate the migration, so their
    // verdicts aren't compared.
    if sol.is_dir() {
        copy_dir(&sol, work);
    }
    if let Ok(text) = fs::read_to_string(sol.join(".removed")) {
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let p = work.join(line);
            if p.is_dir() {
                fs::remove_dir_all(p).unwrap();
            } else {
                let _ = fs::remove_file(p);
            }
        }
    }
}

/// The file the mistake variants change: the first editable file the
/// solution's working copy has.
fn target(l: &Lesson, work: &Path) -> Option<String> {
    l.editable.iter().find(|n| work.join(n).is_file()).cloned()
}

fn is_comment(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with('#') || t.starts_with("--")
}

/// The first whole number in a non-comment line, plus one.
fn bump_number(text: &str) -> Option<String> {
    let re = regex::Regex::new(r"\b\d+\b").unwrap();
    let mut out = String::new();
    let mut done = false;
    for line in text.split_inclusive('\n') {
        if !done && !is_comment(line) {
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

/// The deterministic mistake variants of a solution file.
fn mutants(name: &str, text: &str) -> Vec<(&'static str, String)> {
    let mut out = vec![("emptied", String::new())];
    if let Some(t) = bump_number(text) {
        out.push(("number+1", t));
    }
    let broken = if name.ends_with(".sql") {
        "SELEC oops FROM;\n"
    } else if name.ends_with(".lua") {
        "local = = 1\n"
    } else {
        "this is not valid (\n"
    };
    out.push(("syntax", format!("{text}\n{broken}")));
    out
}

/// What the Run button shows, with the working copy's path shortened as the
/// app shortens it.
fn run_output(m: &Module, l: &Lesson, work: &Path) -> Option<Value> {
    let spec = l.run.as_ref()?;
    let abs = |p: &Path| std::path::absolute(p).unwrap();
    let (module_dir, lesson_dir, work_dir) = (abs(&m.root), abs(&l.dir), abs(work));
    let ctx = CheckContext {
        module_dir: &module_dir,
        lesson_dir: &lesson_dir,
        work_dir: &work_dir,
        answer: None,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    let out = run_button(spec, &ctx);
    Some(match out {
        Ok(p) => shortened(p, &work_dir),
        Err(e) => json!({ "error": e }),
    })
}

fn shortened(mut p: ProcessOutput, work: &Path) -> Value {
    let mut prefixes: Vec<String> = [Some(work.to_path_buf()), fs::canonicalize(work).ok()]
        .into_iter()
        .flatten()
        .map(|p| format!("{}/", p.display()))
        .collect();
    prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
    for pre in &prefixes {
        p.stdout = p.stdout.replace(pre.as_str(), "");
        p.stderr = p.stderr.replace(pre.as_str(), "");
    }
    serde_json::to_value(p).unwrap()
}

fn check(m: &Module, l: &Lesson, work: &Path, answer: Option<&str>) -> Value {
    match check_lesson(&m.root, &l.key, work, answer) {
        Ok(o) => serde_json::to_value(o).unwrap(),
        Err(e) => json!({ "refused": format!("{e:?}") }),
    }
}

fn record(m: &Module, l: &Lesson, work: &Path) -> Value {
    let mut r = json!({ "check": check(m, l, work, None) });
    if let Some(run) = run_output(m, l, work) {
        r["run"] = run;
    }
    r
}

fn lesson_snapshot(m: &Module, l: &Lesson) -> Value {
    let mut inputs = BTreeMap::new();
    let d = tempfile::tempdir().unwrap();
    starter(l, d.path());
    inputs.insert("starter".to_string(), record(m, l, d.path()));

    let d = tempfile::tempdir().unwrap();
    solution(m, l, d.path());
    inputs.insert("solution".to_string(), record(m, l, d.path()));

    if let Some(name) = target(l, d.path()) {
        let text = fs::read_to_string(d.path().join(&name)).unwrap_or_default();
        for (kind, changed) in mutants(&name, &text) {
            let w = tempfile::tempdir().unwrap();
            solution(m, l, w.path());
            fs::write(w.path().join(&name), changed).unwrap();
            inputs.insert(format!("mutant:{kind}"), record(m, l, w.path()));
        }
    }
    serde_json::to_value(inputs).unwrap()
}

/// Every bundled lesson whose check runs code or that has a Run.
fn snapshot() -> BTreeMap<String, Value> {
    let ms = modules();
    let jobs: Vec<(&Module, &Lesson)> = ms
        .iter()
        .flat_map(|m| m.lessons().map(move |l| (m, l)))
        .filter(|(_, l)| l.check.runs_code() || l.run.is_some())
        .collect();
    let next = Mutex::new(0usize);
    let out = Mutex::new(BTreeMap::new());
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some((m, l)) = jobs.get(i) else { break };
                let v = lesson_snapshot(m, l);
                out.lock().unwrap().insert(m.lesson_id(l), v);
            });
        }
    });
    out.into_inner().unwrap()
}

/// Whether a SQL Run the CLI ended with an error is matched as AUTHORING §6
/// allows: still a failure, and its output so far is the start of the CLI's.
fn sql_run_error_allowed(was: &Value, is: &Value) -> bool {
    let failed = |r: &Value| r["exit_code"] != json!(0) || r["stderr"] != json!("");
    if !failed(was) || !failed(is) {
        return false;
    }
    let (was_out, is_out) = (was["stdout"].as_str(), is["stdout"].as_str());
    is["stderr"]
        .as_str()
        .is_some_and(|e| e.starts_with("Error in statement "))
        && matches!((was_out, is_out), (Some(w), Some(i)) if w.starts_with(i))
}

/// A Run record with the host tools' version wording made uniform, so a
/// Run is compared on what the lesson's code did, not on which Neovim or
/// Python printed it:
/// - Neovim 0.10 ends `nvim -l` lines with CRLF and says "E5112: Error while
///   creating lua chunk:" where later versions print LF and "E5112: Lua chunk:";
/// - pydoc (host `python3`) heads a method's page "Help on method_descriptor:"
///   before 3.13 and "Help on method descriptor zfill:" from 3.13.
fn tool_wording(run: &Value) -> Value {
    let mut run = run.clone();
    for key in ["stdout", "stderr"] {
        if let Some(text) = run[key].as_str() {
            let mut t = text.replace("\r\n", "\n");
            for long in [
                "Error while creating lua chunk",
                "Error while calling lua chunk",
            ] {
                t = t.replace(&format!(": {long}: "), ": Lua chunk: ");
            }
            if let Some(rest) = t.strip_prefix("Help on ") {
                if let Some(end) = rest.find(":\n") {
                    if rest[..end].starts_with("method") {
                        t = format!("Help on method:{}", &rest[end + 1..]);
                    }
                }
            }
            run[key] = Value::String(t);
        }
    }
    run
}

/// The differences between one lesson's records, allowing the documented
/// SQL Run error difference for lessons whose Run is now `sql`.
fn lesson_diffs(id: &str, was: &Value, is: &Value, sql_run: bool) -> Vec<String> {
    let mut out = Vec::new();
    let (Some(was), Some(is)) = (was.as_object(), is.as_object()) else {
        return vec![format!("{id}: not an object")];
    };
    let inputs: std::collections::BTreeSet<&String> = was.keys().chain(is.keys()).collect();
    for input in inputs {
        let (w, i) = (&was.get(input), &is.get(input));
        let (Some(w), Some(i)) = (w, i) else {
            out.push(format!("{id} {input}: only in one snapshot"));
            continue;
        };
        if w["check"] != i["check"] {
            out.push(format!(
                "{id} {input} check:\n  before {}\n  after  {}",
                w["check"], i["check"]
            ));
        }
        let (wr, ir) = (&tool_wording(&w["run"]), &tool_wording(&i["run"]));
        if wr != ir && !(sql_run && sql_run_error_allowed(wr, ir)) {
            out.push(format!("{id} {input} run:\n  before {wr}\n  after  {ir}"));
        }
    }
    out
}

#[test]
fn migration_keeps_local_verdicts() {
    let now = snapshot();
    if std::env::var_os("VERDICTS_2C_WRITE").is_some() {
        let text = serde_json::to_string_pretty(&now).unwrap();
        fs::write(FIXTURE, text + "\n").unwrap();
        return;
    }
    let text = fs::read_to_string(FIXTURE)
        .unwrap_or_else(|_| panic!("{FIXTURE} is missing: run with VERDICTS_2C_WRITE=1"));
    let before: BTreeMap<String, Value> = serde_json::from_str(&text).unwrap();
    let sql_runs: std::collections::HashSet<String> = modules()
        .iter()
        .flat_map(|m| {
            m.lessons()
                .filter(|l| l.run.as_ref().is_some_and(|r| r.sql.is_some()))
                .map(|l| m.lesson_id(l))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut diffs = Vec::new();
    for (id, was) in &before {
        match now.get(id) {
            None => diffs.push(format!("{id}: no longer snapshotted")),
            Some(is) => diffs.extend(lesson_diffs(id, was, is, sql_runs.contains(id))),
        }
    }
    // Lessons written after the migration have no "before" to keep. Each
    // later chapter is let in by name, so any other new entry still fails.
    // Phase 16: shell 0.3.0 (chapters 3 to 5), then 0.4.0 (chapters 6 to 8),
    // then the Regex course, then Security practitioner's first two Python chapters,
    // then its chapter 5 (two terminal lessons and a shell project), then part
    // 2's chapter 6 (choice and answer lessons, a terminal lesson, a script
    // lesson and a script project), then its chapter 7 (a terminal lesson),
    // then its chapter 10 (a terminal lesson), then part 3's chapter 12
    // (two terminal lessons and two sshd_config editor lessons), then its
    // chapter 13 (two Python editor lessons), then its chapter 14 (two SQL
    // editor lessons and a SQL project), then its chapter 15 (two terminal
    // lessons and a terminal project), then its chapter 16 (two script
    // lessons and a script project), then its chapter 17 (three Python
    // editor lessons, a SQL editor lesson and a SQL project), then part 4's
    // chapter 18 (a Python editor lesson and a script lesson), then Python
    // 0.3.0's chapters 7 to 14 (Content Wave 5), then Content Wave 6: SQL's
    // chapters 9 to 11 and Vim's chapters 3 to 7, then Content Wave 7: the
    // Lua course's chapters 1 to 4, then Content Wave 8: the Git course's
    // chapters 1 to 7, then Content Wave 9: the Rust course's chapters 1 to 4,
    // then Content Wave 10: its chapters 5 to 9.
    const AFTER_2C: [(&str, &str); 59] = [
        ("shell", "03-reading-and-redirecting"),
        ("shell", "04-pipes-and-filters"),
        ("shell", "05-finding-things"),
        ("shell", "06-permissions-and-environment"),
        ("shell", "07-shell-scripts"),
        ("shell", "08-text-power-tools"),
        ("regex", "01-matching-characters"),
        ("regex", "02-repetition-and-anchors"),
        ("regex", "03-groups"),
        ("regex", "04-regex-in-real-tools"),
        ("security-practitioner-1", "02-hashes-salts-and-macs"),
        ("security-practitioner-1", "03-keys-and-certificates"),
        (
            "security-practitioner-1",
            "05-weaknesses-and-attack-surfaces",
        ),
        ("security-practitioner-2", "01-reading-the-signs"),
        ("security-practitioner-2", "02-ai-threats"),
        ("security-practitioner-2", "05-protecting-data"),
        ("security-practitioner-3", "01-hardening-and-containment"),
        ("security-practitioner-3", "02-protecting-apps-and-email"),
        ("security-practitioner-3", "03-assets-and-vulnerabilities"),
        ("security-practitioner-3", "04-monitoring"),
        ("security-practitioner-3", "05-automation-and-orchestration"),
        ("security-practitioner-3", "06-identity-and-access"),
        ("security-practitioner-4", "01-incidents-and-investigations"),
        ("python", "07-collections"),
        ("python", "08-text"),
        ("python", "09-files"),
        ("python", "10-errors-and-cli"),
        ("python", "11-modules-and-the-standard-library"),
        ("python", "12-testing"),
        ("python", "13-classes"),
        ("python", "14-python-for-data"),
        ("sql", "09-changing-data"),
        ("sql", "10-window-functions"),
        ("sql", "11-modelling-and-performance"),
        ("vim", "03-copy-paste-and-visual"),
        ("vim", "04-search-and-substitute"),
        ("vim", "05-repeat-and-macros"),
        ("vim", "06-jumps-buffers-and-windows"),
        ("vim", "07-formatting-and-ex-power"),
        ("lua", "01-values-and-decisions"),
        ("lua", "02-tables-and-loops"),
        ("lua", "03-functions-and-modules"),
        ("lua", "04-neovims-lua-api"),
        ("git", "01-snapshots"),
        ("git", "02-looking-back"),
        ("git", "03-branches"),
        ("git", "04-conflicts"),
        ("git", "05-undoing"),
        ("git", "06-remotes"),
        ("git", "07-team-workflow"),
        ("rust", "01-first-steps"),
        ("rust", "02-control-flow-and-functions"),
        ("rust", "03-ownership"),
        ("rust", "04-structs-and-enums"),
        ("rust", "05-collections"),
        ("rust", "06-errors"),
        ("rust", "07-traits-and-generics"),
        ("rust", "08-iterators-and-closures"),
        ("rust", "09-modules-files-and-tests"),
    ];
    let later: std::collections::HashSet<String> = modules()
        .iter()
        .flat_map(|m| {
            m.lessons()
                .filter(|l| AFTER_2C.contains(&(m.id.as_str(), l.chapter_dir.as_str())))
                .map(|l| m.lesson_id(l))
                .collect::<Vec<_>>()
        })
        .collect();
    for id in now
        .keys()
        .filter(|k| !before.contains_key(*k) && !later.contains(*k))
    {
        diffs.push(format!("{id}: new in the snapshot"));
    }
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs.join("\n")
    );
}
