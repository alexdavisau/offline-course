//! The shell module's terminal lessons, the Regex course's two (grep and
//! sed) and Security Practitioner part 1's two, run under every POSIX shell
//! a check may meet: `sh`, `dash`, `bash` and `bash --posix` (macOS's `sh`),
//! whichever are installed (`sh` always).
//! For each lesson whose check runs a `check.sh`:
//!
//! - the starter fails (at least one required goal);
//! - the solution passes every goal, stretch goals included;
//! - each mistake variant in `tests/fixtures_shell_variants/<chapter>/<lesson>/<variant>/`
//!   (`tests/fixtures_shell_variants/regex/<chapter>/<lesson>/<variant>/` for
//!   the Regex course, `.../security-practitioner-1/...` and
//!   `.../security-practitioner-2/...`, `.../security-practitioner-3/...` and
//!   `.../security-practitioner-4/...` for Security Practitioner parts 1 to
//!   4, where every such lesson must have some) gives the verdict its
//!   `expect.txt` names.
//!
//! A variant folder is an overlay laid over the starter (or over the starter and
//! the solution, with `base solution` in `expect.txt`), with an optional
//! `.removed` list as in a solution and an optional `.modes` list (`644 kit/a`
//! per line, as a solution's `<lesson>.modes`), set after the overlay.
//! `expect.txt` lines, `#` for comments:
//!
//! ```text
//! base solution             # optional: start from the solution, not the starter
//! starter 664               # optional: starter files 664, not 644 (the umask)
//! - fail >> adds            # a lesson with one check: `-`, then pass or fail <text>
//! report fail the heading   # a project: the goal's argument to check.sh
//! apart pass
//! ```
//!
//! `fail <text>` passes when some fail line contains `<text>`; a bare `fail`, on any failure. Goals a variant
//! doesn't name aren't asserted. Windows runners have no WSL, so this is unix only.
//!
//! Security Practitioner part 3's script checks also run each solution from
//! folders whose names hold an apostrophe and a space, and with a symlink at
//! every name a check swaps a hidden input into (the link's target must stay
//! as it was).
//!
//! File modes: a working copy's starter files get the mode a download gets from
//! the installer's umask, 644 (or 664 for `starter 664`), and files laid over
//! them get 644, before any `.modes` list is applied. A lesson whose check reads
//! modes runs its starter and solution with both 644 and 664 starters, so a
//! `chmod` check that tests a change rather than a target state fails here. The solution's list is
//! `solutions/<chapter>/<lesson>.modes`, beside its folder, which a modes-only
//! lesson doesn't have.

#![cfg(all(feature = "local", unix))]

use std::fs;
use std::os::unix::fs::PermissionsExt;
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

/// The modules whose terminal lessons this runs, each with the folder under
/// `tests/fixtures_shell_variants` that holds its variants.
const MODULES: [(&str, &str); 6] = [
    ("shell", ""),
    ("regex", "regex"),
    ("security-practitioner-1", "security-practitioner-1"),
    ("security-practitioner-2", "security-practitioner-2"),
    ("security-practitioner-3", "security-practitioner-3"),
    ("security-practitioner-4", "security-practitioner-4"),
];

/// Modules with `check.sh` lessons that this file leaves out, each with what
/// runs their should-fail answers instead.
const ELSEWHERE: [(&str, &str); 1] = [(
    "git",
    "`trainer validate modules/git` (the gates' validate step) sets each lesson up and runs its solution and should-fail answers",
)];

/// Every module with a lesson checked by `check.sh` is in [`MODULES`], or
/// named in [`ELSEWHERE`] with what covers it, so a new course's shell
/// checks can't go untested by being left off the list.
#[test]
fn every_module_with_check_sh_lessons_is_covered() {
    let mut with_check_sh: Vec<String> = fs::read_dir(root().join("modules"))
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("module.toml").is_file())
        .filter(|e| {
            let mut found = false;
            for ch in fs::read_dir(e.path()).unwrap().filter_map(|c| c.ok()) {
                if let Ok(ls) = fs::read_dir(ch.path()) {
                    found |= ls
                        .filter_map(|l| l.ok())
                        .any(|l| l.path().join("check.sh").is_file());
                }
            }
            found
        })
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    with_check_sh.sort();
    let mut covered: Vec<String> = MODULES
        .iter()
        .map(|(id, _)| id.to_string())
        .chain(ELSEWHERE.iter().map(|(id, _)| id.to_string()))
        .collect();
    covered.sort();
    assert_eq!(
        with_check_sh, covered,
        "add the module to MODULES (with its variants) or to ELSEWHERE (with what covers it)"
    );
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
    module: PathBuf,
    /// The module's folder under `tests/fixtures_shell_variants` ("" for shell).
    fixtures: &'static str,
    rel: String, // chapter/lesson
    editable: Vec<String>,
    goals: Vec<Goal>,
    /// Its check reads file modes (`perm_of`, `looks_like_drvfs`, `-perm`).
    reads_modes: bool,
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

/// Every lesson of the modules whose check runs `check.sh`.
fn lessons() -> Vec<Lesson> {
    let mut out = Vec::new();
    for (id, fixtures) in MODULES {
        module_lessons(&root().join("modules").join(id), fixtures, &mut out);
    }
    out
}

fn module_lessons(module: &Path, fixtures: &'static str, out: &mut Vec<Lesson>) {
    let mut chapters: Vec<_> = fs::read_dir(module)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.as_bytes()[0].is_ascii_digit())
        .collect();
    chapters.sort();
    for ch in chapters {
        let mut ls: Vec<_> = fs::read_dir(module.join(&ch))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().join("check.sh").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        ls.sort();
        for l in ls {
            let rel = format!("{ch}/{l}");
            let fm = front_matter(&module.join(&rel).join("lesson.md"));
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
            let check_sh = fs::read_to_string(module.join(&rel).join("check.sh")).unwrap();
            out.push(Lesson {
                module: module.to_path_buf(),
                fixtures,
                rel,
                editable,
                goals,
                reads_modes: check_sh.contains("perm"),
            });
        }
    }
}

fn copy_tree(from: &Path, to: &Path) {
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let name = e.file_name();
        let n = name.to_string_lossy();
        if n == ".removed" || n == ".modes" || n == "expect.txt" || n == "answer.txt" {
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

fn set_mode(p: &Path, mode: u32) {
    fs::set_permissions(p, fs::Permissions::from_mode(mode)).unwrap();
}

/// Every file under `dir` gets `mode`.
fn chmod_files(dir: &Path, mode: u32) {
    for e in fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            chmod_files(&e.path(), mode);
        } else {
            set_mode(&e.path(), mode);
        }
    }
}

/// A `.modes` list (`<octal> <path>` per line, `#` comments) set on `work`.
fn apply_modes(list: &Path, work: &Path) {
    let Ok(text) = fs::read_to_string(list) else {
        return;
    };
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (mode, rel) = line.split_once(' ').expect("mode then path");
        let mode = u32::from_str_radix(mode, 8).expect("octal mode");
        set_mode(&work.join(rel.trim()), mode);
    }
}

/// An overlay folder and the modes list set after it.
struct Overlay {
    dir: PathBuf,
    modes: PathBuf,
}

impl Overlay {
    /// A lesson's solution: its folder (absent for a modes-only lesson) and
    /// the `<lesson>.modes` beside it.
    fn solution(lesson: &Lesson) -> Overlay {
        let dir = lesson.module.join("solutions").join(&lesson.rel);
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let modes = dir.with_file_name(format!("{name}.modes"));
        Overlay { dir, modes }
    }

    /// A mistake variant: its folder and the `.modes` inside it.
    fn variant(dir: &Path) -> Overlay {
        Overlay {
            dir: dir.to_path_buf(),
            modes: dir.join(".modes"),
        }
    }
}

/// A fresh working copy: the starter with `starter_mode`, then each overlay in
/// turn, its files 644, then its `.removed` and its modes list.
fn working_copy(lesson: &Lesson, overlays: &[&Overlay], starter_mode: u32) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let src = lesson.module.join(&lesson.rel);
    for rel in &lesson.editable {
        let dst = dir.path().join(rel);
        fs::create_dir_all(dst.parent().unwrap()).unwrap();
        fs::copy(src.join(rel), &dst).unwrap();
        set_mode(&dst, starter_mode);
    }
    for o in overlays {
        if o.dir.is_dir() {
            let tmp = tempfile::tempdir().unwrap();
            copy_tree(&o.dir, tmp.path());
            chmod_files(tmp.path(), 0o644);
            copy_tree(tmp.path(), dir.path());
            apply_removed(&o.dir, dir.path());
        }
        apply_modes(&o.modes, dir.path());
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
    let lesson_dir = lesson.module.join(&lesson.rel);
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
        .env("MODULE_DIR", &lesson.module)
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
        .join(lesson.fixtures)
        .join(&lesson.rel)
}

#[test]
fn shell_lessons_starters_solutions_and_mistakes() {
    let shells = installed(&SHELLS);
    assert!(
        shells.iter().any(|s| s.name == "sh"),
        "sh must be installed"
    );
    // One thread per shell: each runs every lesson, and their findings are
    // joined at the end.
    let all = lessons();
    let per_shell: Vec<(Vec<String>, usize)> = std::thread::scope(|scope| {
        let handles: Vec<_> = shells
            .iter()
            .map(|shell| {
                let all = &all;
                scope.spawn(move || run_shell(shell, all))
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let variants: usize = per_shell.iter().map(|(_, v)| v).sum();
    let problems: Vec<String> = per_shell.into_iter().flat_map(|(p, _)| p).collect();
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
    assert!(variants > 0, "no mistake variants found");
}

/// Every lesson's starter, solution and mistake variants under one shell: the
/// problems found, and how many variants ran (counted under `sh` only).
fn run_shell(shell: &Shell, all: &[Lesson]) -> (Vec<String>, usize) {
    let mut problems = Vec::new();
    let mut variants = 0;
    for lesson in all {
        let solution = Overlay::solution(lesson);
        let modes: &[u32] = if lesson.reads_modes {
            &[0o644, 0o664]
        } else {
            &[0o644]
        };
        for &starter_mode in modes {
            let tag = format!("[{}] {} (starter {starter_mode:o})", shell.name, lesson.rel);
            // The starter fails some required goal.
            let w = working_copy(lesson, &[], starter_mode);
            let mut any_fail = false;
            for g in lesson.goals.iter().filter(|g| !g.optional) {
                match run_goal(shell, lesson, &g.arg, w.path()) {
                    Ok(f) if !f.is_empty() => any_fail = true,
                    Ok(_) => {}
                    Err(e) => problems.push(format!("{tag} starter {}: check broke: {e}", g.arg)),
                }
            }
            if !any_fail {
                problems.push(format!("{tag}: the starter passes"));
            }
            // The solution passes every goal, stretch included.
            let w = working_copy(lesson, &[&solution], starter_mode);
            for g in &lesson.goals {
                match run_goal(shell, lesson, &g.arg, w.path()) {
                    Ok(f) if f.is_empty() => {}
                    Ok(f) => problems.push(format!("{tag} solution {}: {f:?}", g.arg)),
                    Err(e) => problems.push(format!("{tag} solution {}: check broke: {e}", g.arg)),
                }
            }
        }
        let tag = format!("[{}] {}", shell.name, lesson.rel);
        // The mistake variants.
        let Ok(entries) = fs::read_dir(variants_dir(lesson)) else {
            if !lesson.fixtures.is_empty() {
                problems.push(format!("{tag}: no mistake variants"));
            }
            continue;
        };
        let mut vs: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        vs.sort();
        for v in vs {
            let vname = v.file_name().unwrap().to_string_lossy().into_owned();
            let expect = fs::read_to_string(v.join("expect.txt"))
                .unwrap_or_else(|_| panic!("{}: no expect.txt", v.display()));
            let mut base = false;
            let mut starter_mode = 0o644;
            let mut wants = Vec::new();
            for line in expect.lines().map(str::trim) {
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if line == "base solution" {
                    base = true;
                    continue;
                }
                if line == "starter 664" {
                    starter_mode = 0o664;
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
            let variant = Overlay::variant(&v);
            let overlays: Vec<&Overlay> = if base {
                vec![&solution, &variant]
            } else {
                vec![&variant]
            };
            let w = working_copy(lesson, &overlays, starter_mode);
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
                let got = match run_goal(shell, lesson, &goal, w.path()) {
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
    (problems, variants)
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
            let w = working_copy(lesson, &[], 0o644);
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

/// A Security Practitioner part's script lessons, whose checks run the
/// learner's script in a copy of the work folder with hidden inputs swapped
/// in (`_lib/scriptrun.sh`).
struct ScriptPart {
    /// The module's folder, which is also its `fixtures` name.
    module: &'static str,
    /// The chapter holding the script lessons.
    chapter: &'static str,
    /// Each lesson, and the names its swaps write in the copy.
    lessons: &'static [(&'static str, &'static [&'static str])],
}

/// Part 3 (Automation and orchestration): Write a drift report, Add a
/// guardrail and the leaver project.
const SP3_SCRIPTS: ScriptPart = ScriptPart {
    module: "security-practitioner-3",
    chapter: "05-automation-and-orchestration",
    lessons: &[
        (
            "05-automation-and-orchestration/02-desired-state-script",
            &["baseline.txt", "current.txt", "approved.txt", "tonight.txt"],
        ),
        (
            "05-automation-and-orchestration/04-add-a-guardrail",
            &["leavers.txt", "disabled.txt"],
        ),
        (
            "05-automation-and-orchestration/08-automate-the-leaver",
            &["export.csv", "directory.csv", "disabled.txt"],
        ),
    ],
};

/// Part 4 (Incidents and investigations): Build a timeline, whose check
/// swaps each day's three logs in.
const SP4_SCRIPTS: ScriptPart = ScriptPart {
    module: "security-practitioner-4",
    chapter: "01-incidents-and-investigations",
    lessons: &[(
        "01-incidents-and-investigations/09-build-a-timeline",
        &["badge.log", "auth.log", "proxy.log"],
    )],
};

/// Every goal of `lesson` on `work`, under each installed shell; the problems.
fn solution_passes_everywhere(lesson: &Lesson, work: &Path, what: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for shell in installed(&SHELLS) {
        for g in &lesson.goals {
            match run_goal(shell, lesson, &g.arg, work) {
                Ok(f) if f.is_empty() => {}
                Ok(f) => problems.push(format!(
                    "[{}] {} {what} {}: {f:?}",
                    shell.name, lesson.rel, g.arg
                )),
                Err(e) => problems.push(format!(
                    "[{}] {} {what} {}: check broke: {e}",
                    shell.name, lesson.rel, g.arg
                )),
            }
        }
    }
    problems
}

fn assert_no_problems(problems: Vec<String>) {
    assert!(
        problems.is_empty(),
        "{} problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// The part's solutions pass with the course installed, and the work folder
/// kept, under folders whose names hold an apostrophe and a space (`Alex's
/// course`, a WSL profile such as `Sean O'Brien`): no check splices a path
/// into shell text it evaluates.
fn script_checks_pass_from_paths_with_apostrophes(part: &ScriptPart) -> Vec<String> {
    let src = root().join("modules").join(part.module);
    let top = tempfile::tempdir().unwrap();
    let module = top
        .path()
        .join("Alex's course")
        .join(part.module.replace('-', " "));
    for rel in [
        "_lib".to_string(),
        part.chapter.to_string(),
        format!("solutions/{}", part.chapter),
    ] {
        let dst = module.join(&rel);
        fs::create_dir_all(&dst).unwrap();
        copy_tree(&src.join(&rel), &dst);
    }
    let mut all = Vec::new();
    module_lessons(&module, part.module, &mut all);
    let mut problems = Vec::new();
    for (rel, _) in part.lessons {
        let lesson = all
            .iter()
            .find(|l| l.rel == *rel)
            .unwrap_or_else(|| panic!("no lesson {rel}"));
        let w = working_copy(lesson, &[&Overlay::solution(lesson)], 0o644);
        let work = top
            .path()
            .join(format!("Sean O'Brien/{}", rel.replace('/', " ")));
        fs::create_dir_all(&work).unwrap();
        copy_tree(w.path(), &work);
        problems.extend(solution_passes_everywhere(lesson, &work, "solution"));
    }
    problems
}

/// A work folder holding a symlink at each name the part's checks swap a
/// hidden input into: the solution still passes, and the file the link
/// points to, outside the copy, is never written.
fn script_checks_never_write_through_symlinks(part: &ScriptPart) -> Vec<String> {
    let all = lessons();
    let mut problems = Vec::new();
    for (rel, names) in part.lessons {
        let lesson = all
            .iter()
            .find(|l| l.rel == *rel && l.fixtures == part.module)
            .unwrap_or_else(|| panic!("no lesson {rel}"));
        let w = working_copy(lesson, &[&Overlay::solution(lesson)], 0o644);
        let outside = tempfile::tempdir().unwrap();
        for name in names.iter() {
            let target = outside.path().join(name);
            fs::write(&target, "outside the work folder\n").unwrap();
            let link = w.path().join(name);
            if link.exists() {
                fs::remove_file(&link).unwrap();
            }
            std::os::unix::fs::symlink(&target, &link).unwrap();
        }
        problems.extend(solution_passes_everywhere(
            lesson,
            w.path(),
            "with symlinks",
        ));
        for name in names.iter() {
            let got = fs::read_to_string(outside.path().join(name)).unwrap();
            if got != "outside the work folder\n" {
                problems.push(format!("{rel}: the check wrote through the symlink {name}"));
            }
        }
    }
    problems
}

#[test]
fn sp3_script_checks_pass_from_paths_with_apostrophes() {
    assert_no_problems(script_checks_pass_from_paths_with_apostrophes(&SP3_SCRIPTS));
}

#[test]
fn sp3_script_checks_never_write_through_symlinks() {
    assert_no_problems(script_checks_never_write_through_symlinks(&SP3_SCRIPTS));
}

#[test]
fn sp4_timeline_check_passes_from_paths_with_apostrophes() {
    assert_no_problems(script_checks_pass_from_paths_with_apostrophes(&SP4_SCRIPTS));
}

#[test]
fn sp4_timeline_check_never_writes_through_symlinks() {
    assert_no_problems(script_checks_never_write_through_symlinks(&SP4_SCRIPTS));
}
