//! A lesson's file modes (AUTHORING section 9): the Unix permissions the
//! finished work has, for a task such as `chmod 750 kit/backup.sh`. The
//! overlay copies bytes only, so a solution says which modes it needs in
//! `solutions/<chapter>/<lesson>.modes`, one `<octal> <path>` per line
//! (`750 kit/backup.sh`), `#` comments and blank lines allowed.
//!
//! The list sits **beside** the solution folder, not in it, and has no
//! leading dot, so it travels in a module download, a course package and
//! a server's bundle as an ordinary file. Apps before 0.15.0 carry it and
//! never read it: their install takes any plain path, their loader skips
//! `solutions/`, and their overlay reads only the lesson's own folder. A
//! dotfile in the solution folder would be refused by their install
//! (`names a dotfile`) and dropped by a 0.14.0 server's bundles.
//!
//! The modes are set on the scratch copies `validate` and preview build
//! from the starter and the solution, after the overlay and after
//! `.removed`; never on a learner's working copy. The tester only reads the
//! list (it can't chmod through the browser). Only a terminal lesson may
//! have one. Where there are no Unix modes (Windows) setting them does
//! nothing; the list is still checked.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use super::{removed_list, solution_dir, REMOVED_FILE};
use crate::check::files::{safe_join, safe_join_existing};
use crate::diag::Diagnostic;
use crate::module::{Lesson, Module, WorkArea};

/// What ends a lesson's modes list's name: `<lesson folder>.modes`.
pub const MODES_SUFFIX: &str = ".modes";

/// A lesson's modes list: `solutions/<chapter>/<lesson>.modes`.
pub(crate) fn modes_file(m: &Module, l: &Lesson) -> PathBuf {
    m.root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(format!("{}{MODES_SUFFIX}", l.lesson_dir))
}

/// One usable line: set `path` (relative, `.` parts dropped) to `mode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModeEntry {
    pub path: PathBuf,
    pub mode: u32,
    /// Whether `path` is a folder in the finished work.
    pub dir: bool,
}

/// The lesson's modes list, read and checked against its starter and
/// solution.
#[derive(Debug, Default)]
pub(crate) struct Modes {
    pub entries: Vec<ModeEntry>,
    /// Problems, each with its 1-based line in the list where there is one.
    pub problems: Vec<(Option<usize>, String)>,
}

/// A mode as a learner reads it in `ls -l`: `rwxr-x---`.
pub(crate) fn symbolic(mode: u32) -> String {
    (0..9)
        .map(|i| {
            let bit = 1 << (8 - i);
            if mode & bit == 0 {
                '-'
            } else {
                ['r', 'w', 'x'][i % 3]
            }
        })
        .collect()
}

/// A mode token: three octal digits (`750`), or four with a leading `0`.
/// No setuid, setgid or sticky bit: no lesson needs one.
fn parse_mode(tok: &str) -> Option<u32> {
    let digits = match tok.len() {
        3 => tok,
        4 => tok.strip_prefix('0')?,
        _ => return None,
    };
    if !digits.bytes().all(|b| (b'0'..=b'7').contains(&b)) {
        return None;
    }
    u32::from_str_radix(digits, 8).ok()
}

/// A listed path as a relative path with `.` parts dropped: never `..`,
/// never absolute, never a backslash (a module path uses `/`).
pub(super) fn parse_path(raw: &str) -> Result<PathBuf, String> {
    if raw.contains('\\') {
        return Err(format!("{raw} has a backslash — separate folders with /"));
    }
    if Path::new(raw)
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!(
            "{raw} has a `..` part — list paths inside the working copy"
        ));
    }
    safe_join(Path::new(""), raw).map_err(|e| format!("{e} — list paths inside the working copy"))
}

/// One content line: its mode and path, or its problem.
pub(crate) type Line = Result<(u32, PathBuf), String>;

/// Each content line of `text` as `(1-based line, parsed)`. Comments and
/// blank lines are skipped.
pub(crate) fn parse(text: &str) -> Vec<(usize, Line)> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parsed = match line.split_once(char::is_whitespace) {
            None => Err(format!(
                "\"{line}\" needs a mode then a path, like `750 kit/backup.sh`"
            )),
            Some((tok, rest)) => match parse_mode(tok) {
                None => Err(format!(
                    "bad mode \"{tok}\" — write three octal digits, like 750 or 600 (no setuid, setgid or sticky bit)"
                )),
                Some(mode) => {
                    let rest = rest.trim();
                    parse_path(rest).and_then(|p| {
                        if p.as_os_str().is_empty() {
                            Err(format!(
                                "\"{rest}\" names the whole working copy — list the files or folders whose mode changes"
                            ))
                        } else {
                            Ok((mode, p))
                        }
                    })
                }
            },
        };
        out.push((i + 1, parsed));
    }
    out
}

/// The files and folders of the finished work, as relative paths: the
/// starter's `editable` files that exist and aren't removed, and
/// everything in the solution folder but its top-level `answer.txt` and
/// `.removed` (which the overlay leaves out), with every folder above them.
fn finished_work(
    l: &Lesson,
    sol: &Path,
    removed: &super::Removed,
) -> (BTreeSet<PathBuf>, BTreeSet<PathBuf>) {
    let mut files = BTreeSet::new();
    let mut dirs = BTreeSet::new();
    for e in &l.editable {
        let (Ok(rel), Ok(src)) = (safe_join(Path::new(""), e), safe_join(&l.dir, e)) else {
            continue;
        };
        if src.is_file() && !removed.covers(e) {
            files.insert(rel);
        }
    }
    fn walk(
        dir: &Path,
        rel: &Path,
        top: bool,
        files: &mut BTreeSet<PathBuf>,
        dirs: &mut BTreeSet<PathBuf>,
    ) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name();
            if top && (name == "answer.txt" || name == REMOVED_FILE) {
                continue;
            }
            let r = rel.join(&name);
            match e.file_type() {
                Ok(t) if t.is_dir() => {
                    dirs.insert(r.clone());
                    walk(&e.path(), &r, false, files, dirs);
                }
                Ok(t) if t.is_file() => {
                    files.insert(r);
                }
                _ => {}
            }
        }
    }
    walk(sol, Path::new(""), true, &mut files, &mut dirs);
    for f in files.clone() {
        let mut p = f.parent();
        while let Some(d) = p.filter(|d| !d.as_os_str().is_empty()) {
            dirs.insert(d.to_path_buf());
            p = d.parent();
        }
    }
    (files, dirs)
}

/// Reads `file`, the modes list of lesson `l` whose solution folder is
/// `sol` (which may not exist: a task that only changes modes needs no
/// solution files). A listed path must be in the finished work (after the
/// overlay and `.removed`), not in `.removed`, and listed once; a folder
/// must keep `7` for its owner, or the check and the clean-up can't get in.
pub(crate) fn modes_list(l: &Lesson, sol: &Path, file: &Path) -> Modes {
    let mut out = Modes::default();
    let name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match fs::symlink_metadata(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return out,
        Ok(md) if !md.is_file() => {
            out.problems.push((
                None,
                format!("{name} must be a plain file, not a link or folder"),
            ));
            return out;
        }
        _ => {}
    }
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            out.problems
                .push((None, format!("{name} can't be read: {e}")));
            return out;
        }
    };
    // Only a terminal lesson's learner can run `chmod`: in any other work
    // area (editor, web, Neovim, answer, story) or with boxes for answers
    // (`answers`, `choice`) the modes could never be the learner's work.
    if l.work_area != WorkArea::Terminal || l.check.stores_answers() {
        out.problems.push((
            None,
            format!("{name}: a modes list needs a terminal lesson: the learner runs chmod there"),
        ));
        return out;
    }
    let removed = removed_list(l, sol);
    let (files, dirs) = finished_work(l, sol, &removed);
    let mut seen = BTreeSet::new();
    for (line, parsed) in parse(&text) {
        let mut problem = |msg: String| out.problems.push((Some(line), msg));
        let (mode, rel) = match parsed {
            Ok(x) => x,
            Err(msg) => {
                problem(msg);
                continue;
            }
        };
        let shown = rel.to_string_lossy().replace('\\', "/");
        if !seen.insert(rel.clone()) {
            problem(format!("{shown} is listed twice — give each path one mode"));
        } else if removed.paths.iter().any(|r| rel.starts_with(r)) {
            problem(format!(
                "{shown} is in {REMOVED_FILE} — a removed file has no mode to set"
            ));
        } else if dirs.contains(&rel) {
            if mode & 0o700 != 0o700 {
                problem(format!(
                    "{shown} is a folder: its mode must start with 7 (the owner keeps rwx), or the check and the clean-up can't get in"
                ));
            } else {
                out.entries.push(ModeEntry {
                    path: rel,
                    mode,
                    dir: true,
                });
            }
        } else if files.contains(&rel) {
            out.entries.push(ModeEntry {
                path: rel,
                mode,
                dir: false,
            });
        } else {
            problem(format!(
                "{shown} isn't in the finished work — list a starter file or a file or folder the solution holds"
            ));
        }
    }
    out
}

/// The modes list of `l` in module `m`.
pub(crate) fn lesson_modes(m: &Module, l: &Lesson) -> Modes {
    modes_list(l, &solution_dir(m, l), &modes_file(m, l))
}

/// Sets each entry's mode in the scratch copy `work`. Never follows a
/// link: a path through one, or one that is a link, is an error, as is a
/// path that isn't there. Where there are no Unix modes it does nothing.
pub(crate) fn apply(work: &Path, modes: &Modes) -> std::io::Result<()> {
    for e in &modes.entries {
        let p =
            safe_join_existing(work, &e.path.to_string_lossy()).map_err(std::io::Error::other)?;
        let md = fs::symlink_metadata(&p)?;
        if md.file_type().is_symlink() {
            return Err(std::io::Error::other(format!(
                "{} is a symbolic link",
                e.path.display()
            )));
        }
        if md.is_dir() && e.mode & 0o700 != 0o700 {
            return Err(std::io::Error::other(format!(
                "{} is a folder and its owner must keep rwx",
                e.path.display()
            )));
        }
        set_mode(&p, e.mode)?;
    }
    Ok(())
}

#[cfg(unix)]
fn set_mode(p: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(p, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_: &Path, _: u32) -> std::io::Result<()> {
    Ok(())
}

/// Modes-list problems as diagnostics at the list's own lines.
pub(crate) fn problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let file = modes_file(m, l);
    let mut out: Vec<Diagnostic> = lesson_modes(m, l)
        .problems
        .into_iter()
        .map(|(line, message)| Diagnostic {
            file: file.clone(),
            line,
            message,
        })
        .collect();
    // The name in an early plan: a dotfile in the solution folder, which a
    // download drops and an older app's install refuses.
    let inside = solution_dir(m, l).join(MODES_SUFFIX);
    if fs::symlink_metadata(&inside).is_ok() {
        out.push(Diagnostic {
            file: inside,
            line: None,
            message: format!(
                "file modes go beside the solution folder, in solutions/{}/{}{MODES_SUFFIX}: a module download leaves dotfiles out",
                l.chapter_dir, l.lesson_dir
            ),
        });
    }
    out
}

/// A `solutions/<chapter>/<name>.modes` with no lesson folder `<name>` in
/// that chapter: a typo would otherwise leave its lesson's modes unset.
pub(crate) fn stray_lists(m: &Module) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let Ok(chapters) = fs::read_dir(m.root.join("solutions")) else {
        return out;
    };
    let mut found: Vec<(String, String, PathBuf)> = Vec::new();
    for c in chapters.flatten() {
        if !c.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let chapter = c.file_name().to_string_lossy().into_owned();
        let Ok(entries) = fs::read_dir(c.path()) else {
            continue;
        };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(lesson) = name.strip_suffix(MODES_SUFFIX).filter(|s| !s.is_empty()) {
                found.push((chapter.clone(), lesson.to_string(), e.path()));
            }
        }
    }
    found.sort();
    for (chapter, lesson, path) in found {
        let known = m
            .lessons()
            .any(|l| l.chapter_dir == chapter && l.lesson_dir == lesson);
        if !known {
            out.push(Diagnostic {
                file: path,
                line: None,
                message: format!(
                    "no lesson folder {chapter}/{lesson} for this modes list — name it after the lesson's folder"
                ),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::load_module;

    /// The mini fixture's editor lesson as a terminal lesson, with the
    /// given starter files.
    fn lesson(editable: &[&str]) -> (Lesson, tempfile::TempDir) {
        let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
        let mut l = m.lesson("02-file").unwrap().clone();
        l.work_area = WorkArea::Terminal;
        let dir = tempfile::tempdir().unwrap();
        for e in editable {
            let p = dir.path().join(e);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "x").unwrap();
        }
        l.dir = dir.path().to_path_buf();
        l.editable = editable.iter().map(|s| s.to_string()).collect();
        (l, dir)
    }

    fn lines(m: &Modes) -> Vec<Option<usize>> {
        m.problems.iter().map(|(l, _)| *l).collect()
    }

    #[test]
    fn parses_modes_paths_comments_and_blank_lines() {
        let got = parse("# why\n\n750 kit/backup.sh\n  0600   kit/secrets env  \n644 ./a.txt\n");
        let ok: Vec<(usize, u32, PathBuf)> = got
            .into_iter()
            .map(|(n, r)| {
                let (m, p) = r.unwrap();
                (n, m, p)
            })
            .collect();
        assert_eq!(
            ok,
            vec![
                (3, 0o750, PathBuf::from("kit/backup.sh")),
                (4, 0o600, PathBuf::from("kit/secrets env")),
                (5, 0o644, PathBuf::from("a.txt")),
            ]
        );
    }

    #[test]
    fn bad_modes_are_rejected() {
        for tok in [
            "75", "7500", "1750", "4755", "758", "rwx", "u+x", "-750", "07500",
        ] {
            let got = parse(&format!("{tok} a.txt"));
            let msg = got[0].1.as_ref().unwrap_err();
            assert!(msg.contains("bad mode"), "{tok}: {msg}");
        }
        let got = parse("750\n");
        assert!(got[0]
            .1
            .as_ref()
            .unwrap_err()
            .contains("needs a mode then a path"));
    }

    #[test]
    fn paths_that_leave_the_working_copy_are_rejected() {
        for p in ["../x", "a/../b", "/etc/passwd", "kit\\x", ".", "./"] {
            let got = parse(&format!("644 {p}"));
            assert!(got[0].1.is_err(), "{p} was accepted");
        }
    }

    #[test]
    fn symbolic_reads_as_ls_does() {
        assert_eq!(symbolic(0o750), "rwxr-x---");
        assert_eq!(symbolic(0o600), "rw-------");
        assert_eq!(symbolic(0o644), "rw-r--r--");
    }

    #[test]
    fn listed_paths_must_be_in_the_finished_work() {
        let (l, _d) = lesson(&["kit/report.sh", "kit/secrets.env", "junk.txt"]);
        let sol = tempfile::tempdir().unwrap();
        fs::create_dir_all(sol.path().join("kit")).unwrap();
        fs::write(sol.path().join("kit/backup.sh"), "b").unwrap();
        fs::create_dir_all(sol.path().join("kit/inner")).unwrap();
        fs::write(sol.path().join("kit/inner/x.txt"), "x").unwrap();
        fs::write(sol.path().join(REMOVED_FILE), "junk.txt\n").unwrap();
        fs::write(sol.path().join("answer.txt"), "a").unwrap();
        let list = sol.path().join("x.modes");
        fs::write(
            &list,
            "700 kit/report.sh\n600 kit/secrets.env\n750 kit/backup.sh\n755 kit\n\
             644 junk.txt\n644 nope.txt\n644 answer.txt\n644 .removed\n600 kit/report.sh\n600 kit/inner\n999 x\n",
        )
        .unwrap();
        let m = modes_list(&l, sol.path(), &list);
        assert_eq!(
            m.entries
                .iter()
                .map(|e| (e.path.to_str().unwrap(), e.mode, e.dir))
                .collect::<Vec<_>>(),
            vec![
                ("kit/report.sh", 0o700, false),
                ("kit/secrets.env", 0o600, false),
                ("kit/backup.sh", 0o750, false),
                ("kit", 0o755, true),
            ]
        );
        assert_eq!(
            lines(&m),
            vec![
                Some(5),
                Some(6),
                Some(7),
                Some(8),
                Some(9),
                Some(10),
                Some(11)
            ],
            "{m:?}"
        );
        assert!(m.problems[0].1.contains("is in .removed"), "{m:?}");
        assert!(
            m.problems[1].1.contains("isn't in the finished work"),
            "{m:?}"
        );
        assert!(
            m.problems[2].1.contains("isn't in the finished work"),
            "{m:?}"
        );
        assert!(
            m.problems[3].1.contains("isn't in the finished work"),
            "{m:?}"
        );
        assert!(m.problems[4].1.contains("listed twice"), "{m:?}");
        assert!(m.problems[5].1.contains("must start with 7"), "{m:?}");
        assert!(m.problems[6].1.contains("bad mode"), "{m:?}");
    }

    #[test]
    fn no_list_is_no_modes_and_a_missing_solution_folder_is_fine() {
        let (l, _d) = lesson(&["a.sh"]);
        let base = tempfile::tempdir().unwrap();
        let sol = base.path().join("01-x");
        let list = base.path().join("01-x.modes");
        let m = modes_list(&l, &sol, &list);
        assert!(m.entries.is_empty() && m.problems.is_empty());
        fs::write(&list, "755 a.sh\n").unwrap();
        let m = modes_list(&l, &sol, &list);
        assert!(m.problems.is_empty(), "{m:?}");
        assert_eq!(m.entries.len(), 1);
    }

    #[test]
    fn only_a_terminal_lesson_can_set_modes() {
        use crate::module::WorkArea::*;
        let base = tempfile::tempdir().unwrap();
        let list = base.path().join("x.modes");
        fs::write(&list, "755 a.sh\n").unwrap();
        for area in [Answer, Editor, Neovim, Web, Story] {
            let (mut l, _d) = lesson(&["a.sh"]);
            l.work_area = area;
            let m = modes_list(&l, base.path(), &list);
            assert!(m.entries.is_empty(), "{area:?}");
            assert!(
                m.problems[0].1.contains("needs a terminal lesson"),
                "{area:?}: {m:?}"
            );
        }
        // A choice lesson, even in a terminal work area.
        let choice = load_module(Path::new("tests/fixtures_choice/valid")).unwrap();
        let mut l = choice.lessons().next().unwrap().clone();
        assert!(l.check.choice_key().is_some());
        l.work_area = Terminal;
        let m = modes_list(&l, base.path(), &list);
        assert!(m.problems[0].1.contains("needs a terminal lesson"), "{m:?}");
        // The terminal lesson itself is fine.
        let (l, _d) = lesson(&["a.sh"]);
        let m = modes_list(&l, base.path(), &list);
        assert!(m.problems.is_empty(), "{m:?}");
        assert_eq!(m.entries.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_list_is_refused() {
        let (l, _d) = lesson(&["a.sh"]);
        let base = tempfile::tempdir().unwrap();
        fs::write(base.path().join("real"), "755 a.sh\n").unwrap();
        let list = base.path().join("x.modes");
        std::os::unix::fs::symlink(base.path().join("real"), &list).unwrap();
        let m = modes_list(&l, base.path(), &list);
        assert!(m.entries.is_empty());
        assert!(m.problems[0].1.contains("plain file"), "{m:?}");
    }

    #[cfg(unix)]
    #[test]
    fn applying_sets_modes_only_inside_work_and_never_through_a_link() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o7777;
        let base = tempfile::tempdir().unwrap();
        let work = base.path().join("work");
        fs::create_dir_all(work.join("kit")).unwrap();
        fs::write(work.join("kit/backup.sh"), "b").unwrap();
        fs::write(work.join("kit/secrets.env"), "s").unwrap();
        let entries = vec![
            ModeEntry {
                path: "kit/backup.sh".into(),
                mode: 0o750,
                dir: false,
            },
            ModeEntry {
                path: "kit/secrets.env".into(),
                mode: 0o600,
                dir: false,
            },
            ModeEntry {
                path: "kit".into(),
                mode: 0o700,
                dir: true,
            },
        ];
        apply(
            &work,
            &Modes {
                entries,
                problems: vec![],
            },
        )
        .unwrap();
        assert_eq!(mode(&work.join("kit/backup.sh")), 0o750);
        assert_eq!(mode(&work.join("kit/secrets.env")), 0o600);
        assert_eq!(mode(&work.join("kit")), 0o700);

        // A link in the copy is never followed: the outside file keeps its mode.
        let outside = base.path().join("outside.txt");
        fs::write(&outside, "o").unwrap();
        fs::set_permissions(&outside, fs::Permissions::from_mode(0o644)).unwrap();
        std::os::unix::fs::symlink(&outside, work.join("link")).unwrap();
        std::os::unix::fs::symlink(base.path(), work.join("up")).unwrap();
        for p in ["link", "up/outside.txt"] {
            let one = vec![ModeEntry {
                path: p.into(),
                mode: 0o777,
                dir: false,
            }];
            assert!(
                apply(
                    &work,
                    &Modes {
                        entries: one,
                        problems: vec![]
                    }
                )
                .is_err(),
                "{p}"
            );
        }
        assert_eq!(mode(&outside), 0o644);

        // A folder that would lock its owner out is refused even if it got here.
        let lock = vec![ModeEntry {
            path: "kit".into(),
            mode: 0o500,
            dir: true,
        }];
        assert!(apply(
            &work,
            &Modes {
                entries: lock,
                problems: vec![]
            }
        )
        .is_err());
    }
}
