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
//! without it the test compares against it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};
use trainer::check::command::{run_process, ProcessOutput};
use trainer::check::CheckContext;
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
    copy_dir(&sol, work);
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
    };
    let out = run_process(&spec.cmd, spec.timeout_secs, &ctx);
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
    let mut diffs = Vec::new();
    for (id, was) in &before {
        match now.get(id) {
            None => diffs.push(format!("{id}: no longer snapshotted")),
            Some(is) if is != was => diffs.push(format!("{id}:\n  before {was}\n  after  {is}")),
            Some(_) => {}
        }
    }
    for id in now.keys().filter(|k| !before.contains_key(*k)) {
        diffs.push(format!("{id}: new in the snapshot"));
    }
    assert!(
        diffs.is_empty(),
        "{} differences:\n{}",
        diffs.len(),
        diffs.join("\n")
    );
}
