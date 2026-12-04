//! A lesson's should-fail answers (AUTHORING section 9): wrong answers an
//! author lists so `validate` can show the check refuses them. They sit in
//! `solutions/<chapter>/<lesson>.should-fail.toml`, one `[[fail]]` entry
//! per wrong answer:
//!
//! ```toml
//! [[fail]]
//! why = "adds instead of multiplying"      # required: the mistake it stands for
//! files = { "main.py" = "print(3 + 4)\n" }  # or `answer = "…"`, or `answers = ["…"]`
//! steps = "git commit -m wip\n"            # terminal lessons: commands run after `files`
//! message = "12"                            # optional: some failure must say this
//! ```
//!
//! Like the modes list, the file sits **beside** the solution folder and
//! has a plain name, so it travels in a module download, a course package
//! and a server's bundle as an ordinary file, and apps that predate it
//! carry it and never read it: their loader skips `solutions/`, their
//! overlay reads only the lesson's own folder, and their stray-list check
//! looks only for `.modes`.
//!
//! Only `validate` reads it (and so `pack`, which runs `validate`). Install
//! and the import's vetting don't, so a list never changes what a server
//! accepts. Each entry is run on a scratch copy of the starter, never on
//! a learner's working copy.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::modes::parse_path;
use crate::check::CheckSpec;
use crate::diag::Diagnostic;
use crate::module::{Lesson, Module};

/// What ends a lesson's should-fail list's name: `<lesson folder>.should-fail.toml`.
pub const SHOULD_FAIL_SUFFIX: &str = ".should-fail.toml";
/// The most entries one lesson's list may have.
pub const MAX_ENTRIES: usize = 50;
/// The largest list file read.
const MAX_BYTES: u64 = 1024 * 1024;

/// A lesson's should-fail list: `solutions/<chapter>/<lesson>.should-fail.toml`.
pub(crate) fn list_file(m: &Module, l: &Lesson) -> PathBuf {
    m.root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(format!("{}{SHOULD_FAIL_SUFFIX}", l.lesson_dir))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListToml {
    #[serde(default)]
    fail: Vec<toml::Spanned<EntryToml>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryToml {
    why: Option<String>,
    answer: Option<String>,
    answers: Option<Vec<String>>,
    files: Option<BTreeMap<String, String>>,
    steps: Option<String>,
    message: Option<String>,
}

/// What one wrong answer gives the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Input {
    /// An answer lesson's typed answer.
    Answer(String),
    /// An `answers` lesson's boxes, or a `choice` lesson's picks.
    Answers(Vec<String>),
    /// Files laid over a copy of the starter, as (relative path, text).
    Files(Vec<(PathBuf, String)>),
}

/// One usable wrong answer.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub why: String,
    /// The 1-based line of its `[[fail]]` header, when it has one.
    pub line: Option<usize>,
    pub input: Input,
    /// A terminal lesson's commands, run with `sh` after `files` (or on
    /// the set-up starter alone): AUTHORING section 9.
    pub steps: Option<String>,
    pub message: Option<String>,
}

/// A lesson's list, read and checked against the lesson.
#[derive(Debug, Default)]
pub(crate) struct List {
    pub entries: Vec<Entry>,
    /// Problems, each with its 1-based line in the list where there is one.
    pub problems: Vec<(Option<usize>, String)>,
}

/// Which field a lesson's wrong answers use.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Takes {
    Answer,
    Answers,
    Files,
}

impl Takes {
    fn of(l: &Lesson) -> Self {
        match l.check {
            CheckSpec::Answers { .. } | CheckSpec::Choice { .. } => Takes::Answers,
            _ if l.work_area.keeps_answer() => Takes::Answer,
            _ => Takes::Files,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Takes::Answer => "answer",
            Takes::Answers => "answers",
            Takes::Files => "files",
        }
    }
}

/// The 1-based line of the byte offset `at` in `text`.
fn line_of(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].matches('\n').count() + 1
}

/// The lesson's list, or an empty one when it has none.
pub(crate) fn read(m: &Module, l: &Lesson) -> List {
    let file = list_file(m, l);
    let mut out = List::default();
    let meta = match fs::symlink_metadata(&file) {
        Ok(meta) => meta,
        Err(_) => return out,
    };
    if meta.file_type().is_symlink() {
        out.problems
            .push((None, "a should-fail list can't be a symbolic link".into()));
        return out;
    }
    if !meta.is_file() {
        out.problems
            .push((None, "a should-fail list must be a file".into()));
        return out;
    }
    if meta.len() > MAX_BYTES {
        out.problems.push((
            None,
            format!(
                "{} bytes — a should-fail list may be at most 1 MiB",
                meta.len()
            ),
        ));
        return out;
    }
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) => {
            out.problems.push((None, format!("cannot read it: {e}")));
            return out;
        }
    };
    let terminal = l.work_area == crate::module::WorkArea::Terminal;
    parse(&text, Takes::of(l), terminal, &mut out);
    if l.work_area == crate::module::WorkArea::Editor {
        not_editable(l, &mut out);
    }
    out
}

/// An editor lesson's entries may only write its editable files: the server
/// keeps and sends only those, so with `--sandbox` any other file never
/// reaches the check, and the entry would fail for the wrong reason. Such
/// an entry is a problem, and is not run.
fn not_editable(l: &Lesson, out: &mut List) {
    let editable: Vec<PathBuf> = l.editable.iter().map(PathBuf::from).collect();
    let mut kept = Vec::with_capacity(out.entries.len());
    for e in std::mem::take(&mut out.entries) {
        let stray = match &e.input {
            Input::Files(files) => files
                .iter()
                .map(|(p, _)| p)
                .find(|p| !editable.iter().any(|ed| ed == *p)),
            _ => None,
        };
        match stray {
            Some(p) => out.problems.push((
                e.line,
                format!(
                    "\"{}\" writes {}, which isn't one of the lesson's editable files: the check would never see it — give only editable files",
                    e.why,
                    p.display()
                ),
            )),
            None => kept.push(e),
        }
    }
    out.entries = kept;
}

fn parse(text: &str, takes: Takes, terminal: bool, out: &mut List) {
    let parsed: ListToml = match toml::from_str(text) {
        Ok(p) => p,
        Err(e) => {
            let line = e.span().map(|s| line_of(text, s.start));
            out.problems.push((
                line,
                format!("isn't valid TOML: {}", e.message().trim_end()),
            ));
            return;
        }
    };
    if parsed.fail.is_empty() {
        out.problems.push((
            None,
            "lists no wrong answers — add a [[fail]] entry, or delete the file".into(),
        ));
        return;
    }
    if parsed.fail.len() > MAX_ENTRIES {
        out.problems.push((
            None,
            format!(
                "{} wrong answers — at most {MAX_ENTRIES} per lesson",
                parsed.fail.len()
            ),
        ));
        return;
    }
    let mut seen = HashSet::new();
    for e in parsed.fail {
        // The entry's own line, from where the TOML parser found it.
        let line = Some(line_of(text, e.span().start));
        let e = e.into_inner();
        let Some(why) = e.why.as_deref().map(str::trim).filter(|w| !w.is_empty()) else {
            out.problems.push((
                line,
                "a [[fail]] entry needs a why: the mistake it stands for".into(),
            ));
            continue;
        };
        let why = why.to_string();
        if !seen.insert(why.to_lowercase()) {
            out.problems.push((
                line,
                format!("the why \"{why}\" is used twice — give each wrong answer its own"),
            ));
            continue;
        }
        let given: Vec<Takes> = [
            e.answer.is_some().then_some(Takes::Answer),
            e.answers.is_some().then_some(Takes::Answers),
            e.files.is_some().then_some(Takes::Files),
        ]
        .into_iter()
        .flatten()
        .collect();
        let steps = match e.steps {
            Some(_) if !terminal => {
                out.problems.push((
                    line,
                    format!("\"{why}\" has steps, but steps are only for terminal lessons"),
                ));
                continue;
            }
            Some(st) if st.trim().is_empty() => {
                out.problems.push((
                    line,
                    format!("\"{why}\" has empty steps — give the commands, or leave steps out"),
                ));
                continue;
            }
            st => st,
        };
        let input = match given.as_slice() {
            // Steps alone: run on the set-up starter.
            [] if steps.is_some() => Input::Files(vec![]),
            [] if terminal => {
                out.problems.push((
                    line,
                    format!("\"{why}\" needs files or steps: this lesson takes either"),
                ));
                continue;
            }
            [] => {
                out.problems.push((
                    line,
                    format!(
                        "\"{why}\" needs one of answer, answers or files: this lesson takes {}",
                        takes.name()
                    ),
                ));
                continue;
            }
            [one] if *one != takes => {
                out.problems.push((
                    line,
                    format!(
                        "\"{why}\" uses {}, but this lesson takes {}",
                        one.name(),
                        takes.name()
                    ),
                ));
                continue;
            }
            [_] => match (e.answer, e.answers, e.files) {
                (Some(a), _, _) => Input::Answer(a),
                (_, Some(a), _) => Input::Answers(a),
                (_, _, Some(files)) => match file_paths(&why, files) {
                    Ok(f) => Input::Files(f),
                    Err(msg) => {
                        out.problems.push((line, msg));
                        continue;
                    }
                },
                _ => unreachable!("one field is given"),
            },
            _ => {
                out.problems.push((
                    line,
                    format!("\"{why}\" has more than one of answer, answers and files — give one"),
                ));
                continue;
            }
        };
        out.entries.push(Entry {
            why,
            line,
            input,
            steps,
            message: e.message.filter(|m| !m.trim().is_empty()),
        });
    }
}

/// An entry's files as relative paths inside the working copy.
fn file_paths(
    why: &str,
    files: BTreeMap<String, String>,
) -> Result<Vec<(PathBuf, String)>, String> {
    if files.is_empty() {
        return Err(format!(
            "\"{why}\" has an empty files table — name at least one file"
        ));
    }
    let mut seen = HashSet::new();
    files
        .into_iter()
        .map(|(raw, text)| {
            let p = parse_path(&raw).map_err(|e| format!("\"{why}\": {e}"))?;
            if p.as_os_str().is_empty() {
                return Err(format!("\"{why}\": \"{raw}\" names no file"));
            }
            if !seen.insert(p.clone()) {
                return Err(format!(
                    "\"{why}\": {} is named twice — give each file once",
                    p.display()
                ));
            }
            Ok((p, text))
        })
        .collect()
}

/// The list's problems as diagnostics, at the list file.
pub(crate) fn diagnostics(m: &Module, l: &Lesson, list: &List) -> Vec<Diagnostic> {
    let file = list_file(m, l);
    list.problems
        .iter()
        .map(|(line, message)| Diagnostic {
            file: file.clone(),
            line: *line,
            message: message.clone(),
        })
        .collect()
}

/// Lists no lesson owns: a `<name>.should-fail.toml` with no lesson folder
/// `<name>` in its chapter (a typo), and one inside a solution folder,
/// where it would be laid over the starter as a solution file.
pub(crate) fn stray_lists(m: &Module) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let Ok(chapters) = fs::read_dir(m.root.join("solutions")) else {
        return out;
    };
    let mut found: Vec<(String, String, PathBuf)> = Vec::new();
    let mut inside: Vec<PathBuf> = Vec::new();
    let mut loose: Vec<PathBuf> = Vec::new();
    for c in chapters.flatten() {
        if !c.file_type().is_ok_and(|t| t.is_dir()) {
            if c.file_name()
                .to_string_lossy()
                .ends_with(SHOULD_FAIL_SUFFIX)
            {
                loose.push(c.path());
            }
            continue;
        }
        let chapter = c.file_name().to_string_lossy().into_owned();
        let Ok(entries) = fs::read_dir(c.path()) else {
            continue;
        };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(lesson) = name
                .strip_suffix(SHOULD_FAIL_SUFFIX)
                .filter(|s| !s.is_empty())
            {
                found.push((chapter.clone(), lesson.to_string(), e.path()));
            } else if e.file_type().is_ok_and(|t| t.is_dir()) {
                lists_within(&e.path(), &mut inside);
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
                    "no lesson folder {chapter}/{lesson} for this should-fail list — name it after the lesson's folder"
                ),
            });
        }
    }
    loose.sort();
    out.extend(loose.into_iter().map(|path| Diagnostic {
        file: path,
        line: None,
        message: "a should-fail list goes in its chapter's folder: solutions/<chapter>/<lesson>.should-fail.toml".into(),
    }));
    inside.sort();
    out.extend(inside.into_iter().map(|path| Diagnostic {
        file: path,
        line: None,
        message: "a should-fail list goes beside the solution folder, not in it: solutions/<chapter>/<lesson>.should-fail.toml".into(),
    }));
    out
}

/// Every `*.should-fail.toml` under `dir`, never following a link.
fn lists_within(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            lists_within(&e.path(), out);
        } else if e
            .file_name()
            .to_string_lossy()
            .ends_with(SHOULD_FAIL_SUFFIX)
        {
            out.push(e.path());
        }
    }
}

/// Every message an outcome gives: its failures, and each goal's, also as
/// `<goal>: <message>`.
pub(crate) fn messages(o: &crate::check::CheckOutcome) -> Vec<String> {
    let mut out = o.failures.clone();
    for c in o.criteria.iter().flatten() {
        for f in &c.failures {
            out.push(f.clone());
            out.push(format!("{}: {f}", c.name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str, takes: Takes) -> List {
        let mut out = List::default();
        parse(text, takes, false, &mut out);
        out
    }

    fn parsed_files(text: &str) -> List {
        parsed(text, Takes::Files)
    }

    fn parsed_terminal(text: &str) -> List {
        let mut out = List::default();
        parse(text, Takes::Files, true, &mut out);
        out
    }

    #[test]
    fn a_terminal_entry_may_give_steps_alone_or_with_files() {
        let l = parsed_terminal(
            "[[fail]]\nwhy = \"a\"\nsteps = \"git add x\\n\"\n\n\
             [[fail]]\nwhy = \"b\"\nfiles = { \"x\" = \"1\" }\nsteps = \"git add x\"\n",
        );
        assert!(l.problems.is_empty(), "{:?}", l.problems);
        assert_eq!(l.entries[0].input, Input::Files(vec![]));
        assert_eq!(l.entries[0].steps.as_deref(), Some("git add x\n"));
        assert_eq!(l.entries[1].steps.as_deref(), Some("git add x"));
    }

    #[test]
    fn steps_are_for_terminal_lessons_only_and_never_empty() {
        let l = parsed(
            "[[fail]]\nwhy = \"a\"\nfiles = { \"x\" = \"1\" }\nsteps = \"ls\"\n",
            Takes::Files,
        );
        assert_eq!(
            l.problems,
            vec![(
                Some(1),
                "\"a\" has steps, but steps are only for terminal lessons".to_string()
            )]
        );
        let l = parsed_terminal("[[fail]]\nwhy = \"a\"\nsteps = \"  \"\n");
        assert_eq!(
            l.problems,
            vec![(
                Some(1),
                "\"a\" has empty steps — give the commands, or leave steps out".to_string()
            )]
        );
        let l = parsed_terminal("[[fail]]\nwhy = \"a\"\n");
        assert_eq!(
            l.problems,
            vec![(
                Some(1),
                "\"a\" needs files or steps: this lesson takes either".to_string()
            )]
        );
    }

    #[test]
    fn an_editor_entry_writing_a_file_that_isnt_editable_is_a_problem() {
        let m = crate::module::load_module(Path::new("tests/fixtures/mini")).unwrap();
        let mut l = m.lesson("02-file").unwrap().clone();
        l.work_area = crate::module::WorkArea::Editor;
        l.editable = vec!["main.py".into()];
        let mut out = parsed_files(
            "[[fail]]\nwhy = \"a\"\nfiles = { \"main.py\" = \"x\" }\n\n[[fail]]\nwhy = \"b\"\nfiles = { \"main.py\" = \"x\", \"data.csv\" = \"y\" }\n",
        );
        not_editable(&l, &mut out);
        assert_eq!(
            out.entries
                .iter()
                .map(|e| e.why.as_str())
                .collect::<Vec<_>>(),
            ["a"]
        );
        assert_eq!(out.problems.len(), 1, "{:?}", out.problems);
        assert_eq!(out.problems[0].0, Some(5));
        assert!(out.problems[0].1.contains("data.csv"), "{:?}", out.problems);
    }

    #[test]
    fn entry_lines_come_from_the_toml_not_a_text_scan() {
        // A spaced header, and a file body holding a line that looks like one.
        let l = parsed_files(
            "[[ fail ]]\nwhy = \"a\"\nfiles = { \"x.toml\" = \"\"\"\n[[fail]]\n\"\"\" }\n\n[[fail]]\nwhy = \"b\"\nfiles = { \"x.toml\" = \"y\" }\n",
        );
        assert!(l.problems.is_empty(), "{:?}", l.problems);
        assert_eq!(
            l.entries.iter().map(|e| e.line).collect::<Vec<_>>(),
            [Some(1), Some(7)]
        );
        // The inline form: each entry's own line.
        let l = parsed(
            "fail = [\n  { why = \"a\", answer = \"x\" },\n  { why = \"b\", answer = \"y\" },\n]\n",
            Takes::Answer,
        );
        assert!(l.problems.is_empty(), "{:?}", l.problems);
        assert_eq!(
            l.entries.iter().map(|e| e.line).collect::<Vec<_>>(),
            [Some(2), Some(3)]
        );
    }

    #[test]
    fn entries_keep_their_header_lines() {
        let l = parsed(
            "# a comment\n[[fail]]\nwhy = \"a\"\nanswer = \"x\"\n\n  [[fail]]\nwhy = \"b\"\nanswer = \"y\"\nmessage = \" \"\n",
            Takes::Answer,
        );
        assert!(l.problems.is_empty(), "{:?}", l.problems);
        assert_eq!(l.entries.len(), 2);
        assert_eq!(l.entries[0].line, Some(2));
        assert_eq!(l.entries[1].line, Some(6));
        assert_eq!(l.entries[1].input, Input::Answer("y".into()));
        // A blank message is no message.
        assert_eq!(l.entries[1].message, None);
    }

    #[test]
    fn files_become_relative_paths() {
        let l = parsed(
            "[[fail]]\nwhy = \"a\"\nfiles = { \"./kit/a.sh\" = \"x\", \"b.txt\" = \"\" }\n",
            Takes::Files,
        );
        assert!(l.problems.is_empty(), "{:?}", l.problems);
        assert_eq!(
            l.entries[0].input,
            Input::Files(vec![
                (PathBuf::from("kit/a.sh"), "x".into()),
                (PathBuf::from("b.txt"), "".into()),
            ])
        );
    }

    #[test]
    fn a_toml_error_names_its_line() {
        let l = parsed("[[fail]]\nwhy = \"a\"\nanswer = \n", Takes::Answer);
        assert_eq!(l.problems.len(), 1, "{:?}", l.problems);
        assert_eq!(l.problems[0].0, Some(3));
    }

    #[test]
    fn the_same_file_twice_is_a_problem() {
        let l = parsed(
            "[[fail]]\nwhy = \"a\"\nfiles = { \"a.txt\" = \"x\", \"./a.txt\" = \"y\" }\n",
            Takes::Files,
        );
        assert!(l.entries.is_empty());
        assert!(
            l.problems[0].1.contains("a.txt is named twice"),
            "{:?}",
            l.problems
        );
    }

    #[test]
    fn an_empty_files_table_is_a_problem() {
        let l = parsed("[[fail]]\nwhy = \"a\"\nfiles = {}\n", Takes::Files);
        assert!(
            l.problems[0].1.contains("empty files table"),
            "{:?}",
            l.problems
        );
    }
}
