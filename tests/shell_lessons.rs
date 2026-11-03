//! The shell module's terminal lessons, run under every POSIX shell a check may
//! meet: `sh`, `dash`, `bash` and `bash --posix` (macOS's `sh`), whichever are
//! installed (`sh` always). For each lesson whose check runs a `check.sh`:
//!
//! - the starter fails (at least one required goal);
//! - the solution passes every goal, stretch goals included;
//! - each mistake variant in `tests/fixtures_shell_variants/<chapter>/<lesson>/<variant>/`
//!   gives the verdict its `expect.txt` names.
//!
//! A variant folder is an overlay laid over the starter (or over the starter and
//! the solution, with `base solution` in `expect.txt`), with an optional
//! `.removed` list as in a solution. `expect.txt` lines, `#` for comments:
//!
//! ```text
//! base solution             # optional: start from the solution, not the starter
//! - fail >> adds            # a lesson with one check: `-`, then pass or fail <text>
//! report fail the heading   # a project: the goal's argument to check.sh
//! apart pass
//! ```
//!
//! `fail <text>` passes when some fail line contains `<text>`; a bare `fail`, on any failure. Goals a variant
//! doesn't name aren't asserted. Windows runners have no WSL, so this is unix only.

#![cfg(all(feature = "local", unix))]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

struct Shell {
    name: &'static str,
    prog: &'static str,
    flags: &'static [&'static str],
}

const SHELLS: [Shell; 4] = [
    Shell {
        name: "sh",
        prog: "sh",
        flags: &[],
    },
    Shell {
        name: "dash",
        prog: "dash",
        flags: &[],
    },
    Shell {
        name: "bash",
        prog: "bash",
        flags: &[],
    },
    Shell {
        name: "bash --posix",
        prog: "bash",
        flags: &["--posix"],
    },
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn module() -> PathBuf {
    root().join("modules/shell")
}

fn installed(shells: &[Shell]) -> Vec<&Shell> {
    shells
        .iter()
        .filter(|s| {
            Command::new(s.prog)
                .args(s.flags)
                .args(["-c", "exit 0"])
                .status()
                .map(|st| st.success())
                .unwrap_or(false)
        })
        .collect()
}

/// One goal: its argument to check.sh (`-` for none) and whether it's a stretch.
struct Goal {
    arg: String,
    optional: bool,
}

struct Lesson {
    rel: String, // chapter/lesson
    editable: Vec<String>,
    goals: Vec<Goal>,
}

/// The goal argument in a run line such as `exec sh "$LESSON_DIR/check.sh" apart`.
fn goal_arg(run: &toml::Value) -> Option<String> {
    let line = run.as_array()?.get(2)?.as_str()?;
    let rest = line.split("check.sh\"").nth(1)?.trim();
    Some(if rest.is_empty() {
        "-".into()
    } else {
        rest.into()
    })
}

fn front_matter(path: &Path) -> toml::Value {
    let text = fs::read_to_string(path).unwrap();
    let body = text.strip_prefix("+++\n").expect("front matter");
    let end = body.find("\n+++\n").expect("closing +++");
    toml::from_str(&body[..end]).unwrap()
}

/// Every lesson of the module whose check runs `check.sh`.
fn lessons() -> Vec<Lesson> {
    let mut out = Vec::new();
    let mut chapters: Vec<_> = fs::read_dir(module())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.as_bytes()[0].is_ascii_digit())
        .collect();
    chapters.sort();
    for ch in chapters {
        let mut ls: Vec<_> = fs::read_dir(module().join(&ch))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().join("check.sh").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        ls.sort();
        for l in ls {
            let rel = format!("{ch}/{l}");
            let fm = front_matter(&module().join(&rel).join("lesson.md"));
            let editable = fm
                .get("editable")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
                .unwrap_or_default();
            let check = &fm["check"];
            let mut goals = Vec::new();
            match check["type"].as_str().unwrap() {
                "command" => goals.push(Goal {
                    arg: goal_arg(&check["run"]).unwrap(),
                    optional: false,
                }),
                "criteria" => {
                    for item in check["items"].as_array().unwrap() {
                        let c = &item["check"];
                        assert_eq!(c["type"].as_str(), Some("command"), "{rel}");
                        goals.push(Goal {
                            arg: goal_arg(&c["run"]).unwrap(),
                            optional: item.get("optional").and_then(|v| v.as_bool()) == Some(true),
                        });
                    }
                }
                other => panic!("{rel}: unexpected check type {other}"),
            }
            out.push(Lesson {
                rel,
                editable,
                goals,
            });
        }
    }
    out
}

fn copy_tree(from: &Path, to: &Path) {
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let name = e.file_name();
        let n = name.to_string_lossy();
        if n == ".removed" || n == "expect.txt" || n == "answer.txt" {
            continue;
        }
        let dst = to.join(&name);
        if e.file_type().unwrap().is_dir() {
            fs::create_dir_all(&dst).unwrap();
            copy_tree(&e.path(), &dst);
        } else {
            fs::copy(e.path(), &dst).unwrap();
        }
    }
}

fn apply_removed(overlay: &Path, work: &Path) {
    let Ok(text) = fs::read_to_string(overlay.join(".removed")) else {
        return;
    };
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p = work.join(line);
        if p.is_dir() {
            fs::remove_dir_all(&p).unwrap();
        } else if p.exists() {
            fs::remove_file(&p).unwrap();
        }
    }
}

/// A fresh working copy: the starter, then each overlay in turn.
fn working_copy(lesson: &Lesson, overlays: &[PathBuf]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let src = module().join(&lesson.rel);
    for rel in &lesson.editable {
        let dst = dir.path().join(rel);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::copy(src.join(rel), dst).unwrap();
    }
    for o in overlays {
        copy_tree(o, dir.path());
        apply_removed(o, dir.path());
    }
    dir
}

/// Runs one goal; Ok(fail messages) or Err(why the check itself broke).
fn run_goal(
    shell: &Shell,
    lesson: &Lesson,
    goal: &str,
    work: &Path,
) -> Result<Vec<String>, String> {
    let lesson_dir = module().join(&lesson.rel);
    let tmp = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(shell.prog);
    cmd.args(shell.flags).arg(lesson_dir.join("check.sh"));
    if goal != "-" {
        cmd.arg(goal);
    }
    let out = cmd
        .current_dir(work)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", tmp.path())
        .env("TMPDIR", tmp.path())
        .env("LANG", "C.UTF-8")
        .env("MODULE_DIR", module())
        .env("LESSON_DIR", &lesson_dir)
        .env("WORK_DIR", work)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "exit {:?}: {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let mut fails = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let t = line.trim_start();
        if t.starts_with("{\"fail\"") {
            let v: serde_json::Value =
                serde_json::from_str(t).map_err(|e| format!("malformed fail line {t}: {e}"))?;
            let obj = v.as_object().ok_or("fail line isn't an object")?;
            if obj.len() != 1 {
                return Err(format!("fail line has extra keys: {t}"));
            }
            fails.push(
                obj["fail"]
                    .as_str()
                    .ok_or("fail isn't a string")?
                    .to_string(),
            );
        }
    }
    Ok(fails)
}

fn variants_dir(lesson: &Lesson) -> PathBuf {
    root()
        .join("tests/fixtures_shell_variants")
        .join(&lesson.rel)
}

#[test]
fn shell_lessons_starters_solutions_and_mistakes() {
    let shells = installed(&SHELLS);
    assert!(
        shells.iter().any(|s| s.name == "sh"),
        "sh must be installed"
    );
    let mut problems = Vec::new();
    let mut variants = 0;
    for lesson in lessons() {
        let solution = module().join("solutions").join(&lesson.rel);
        for shell in &shells {
            let tag = format!("[{}] {}", shell.name, lesson.rel);
            // The starter fails some required goal.
            let w = working_copy(&lesson, &[]);
            let mut any_fail = false;
            for g in lesson.goals.iter().filter(|g| !g.optional) {
                match run_goal(shell, &lesson, &g.arg, w.path()) {
                    Ok(f) if !f.is_empty() => any_fail = true,
                    Ok(_) => {}
                    Err(e) => problems.push(format!("{tag} starter {}: check broke: {e}", g.arg)),
                }
            }
            if !any_fail {
                problems.push(format!("{tag}: the starter passes"));
            }
            // The solution passes every goal, stretch included.
            let w = working_copy(&lesson, std::slice::from_ref(&solution));
            for g in &lesson.goals {
                match run_goal(shell, &lesson, &g.arg, w.path()) {
                    Ok(f) if f.is_empty() => {}
                    Ok(f) => problems.push(format!("{tag} solution {}: {f:?}", g.arg)),
                    Err(e) => problems.push(format!("{tag} solution {}: check broke: {e}", g.arg)),
                }
            }
            // The mistake variants.
            let Ok(entries) = fs::read_dir(variants_dir(&lesson)) else {
                continue;
            };
            let mut vs: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            vs.sort();
            for v in vs {
                let vname = v.file_name().unwrap().to_string_lossy().into_owned();
                let expect = fs::read_to_string(v.join("expect.txt"))
                    .unwrap_or_else(|_| panic!("{}: no expect.txt", v.display()));
                let mut overlays = Vec::new();
                let mut wants = Vec::new();
                for line in expect.lines().map(str::trim) {
                    if line.is_empty() || line.starts_with('#') {
                        continue;
                    }
                    if line == "base solution" {
                        overlays.push(solution.clone());
                        continue;
                    }
                    let (goal, rest) = line.split_once(' ').expect("goal then verdict");
                    wants.push((goal.to_string(), rest.to_string()));
                }
                assert!(
                    !wants.is_empty(),
                    "{}: expect.txt names no goal",
                    v.display()
                );
                overlays.push(v.clone());
                let w = working_copy(&lesson, &overlays);
                if shell.name == "sh" {
                    variants += 1;
                }
                for (goal, want) in wants {
                    assert!(
                        lesson.goals.iter().any(|g| g.arg == goal),
                        "{}: no goal {goal} in {}",
                        v.display(),
                        lesson.rel
                    );
                    let got = match run_goal(shell, &lesson, &goal, w.path()) {
                        Ok(f) => f,
                        Err(e) => {
                            problems.push(format!("{tag} {vname} {goal}: check broke: {e}"));
                            continue;
                        }
                    };
                    let ok = if want == "pass" {
                        got.is_empty()
                    } else if want == "fail" {
                        !got.is_empty()
                    } else if let Some(text) = want.strip_prefix("fail ") {
                        got.iter().any(|m| m.contains(text))
                    } else {
                        panic!(
                            "{}: verdict must be pass, fail or fail <text>: {want}",
                            v.display()
                        );
                    };
                    if !ok {
                        problems.push(format!("{tag} {vname} {goal}: wanted {want}, got {got:?}"));
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
    assert!(variants > 0, "no mistake variants found");
}

/// The `find -mtime` lessons, run on a working copy whose files all carry an
/// old date. A copy can keep the module's own dates (macOS clones the file,
/// Windows keeps the last-write time) and a working copy can sit for months,
/// so `setup.sh` must set every scan's date, fresh ones included. The learner's
/// correct commands then pass whatever date the copy started with.
#[test]
fn find_mtime_lessons_pass_on_an_aged_copy() {
    // (lesson, the learner's commands, goal)
    const CASES: [(&str, &str, &str); 2] = [
        (
            "05-finding-things/03-find-by-age",
            "sh setup.sh && find scans -type f -mtime +30 > old.txt",
            "-",
        ),
        (
            "05-finding-things/09-find-tagged-notes",
            "sh setup.sh && find 'Shared Drive/Scans' -type f -mtime +30 > old-scans.txt",
            "old",
        ),
    ];
    let all = lessons();
    let mut problems = Vec::new();
    for shell in installed(&SHELLS) {
        for (rel, commands, goal) in CASES {
            let lesson = all
                .iter()
                .find(|l| l.rel == rel)
                .unwrap_or_else(|| panic!("no lesson {rel}"));
            let w = working_copy(lesson, &[]);
            let aged = format!("find . -type f -exec touch -t 202401010000 {{}} + && {commands}");
            let st = Command::new(shell.prog)
                .args(shell.flags)
                .args(["-c", &aged])
                .current_dir(w.path())
                .output()
                .unwrap();
            if !st.status.success() {
                problems.push(format!(
                    "[{}] {rel}: commands failed: {}",
                    shell.name,
                    String::from_utf8_lossy(&st.stderr)
                ));
                continue;
            }
            match run_goal(shell, lesson, goal, w.path()) {
                Ok(f) if f.is_empty() => {}
                Ok(f) => problems.push(format!("[{}] {rel} {goal}: {f:?}", shell.name)),
                Err(e) => problems.push(format!("[{}] {rel} {goal}: check broke: {e}", shell.name)),
            }
        }
    }
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
