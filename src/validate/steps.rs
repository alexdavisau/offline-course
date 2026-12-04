//! A solution's steps (AUTHORING section 9): `solutions/<chapter>/<lesson>.steps.sh`,
//! beside the lesson's solution folder, a shell script `validate` and
//! preview run in their scratch copy after the overlay, `.removed` and the
//! modes list. It's for work that isn't files, such as a Git repository's
//! commits: a module download can't carry a `.git` folder (it carries no
//! dotfiles), so the solution is the commands a learner would type.
//!
//! Why beside, not in, the solution folder: a file in the folder would be
//! laid over the working copy as part of the finished work. A plain file
//! beside it travels in a download, a package and a server's bundle, and
//! apps before it carry it and ignore it, as with a modes list.

use std::fs;
use std::path::PathBuf;

use crate::diag::Diagnostic;
use crate::module::{Lesson, Module, WorkArea};

/// The name a lesson's steps take: `<lesson folder>.steps.sh`.
pub const STEPS_SUFFIX: &str = ".steps.sh";

/// The lesson's steps file, whether or not it exists.
pub(crate) fn steps_file(m: &Module, l: &Lesson) -> PathBuf {
    m.root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(format!("{}{STEPS_SUFFIX}", l.lesson_dir))
}

/// The lesson's steps file when it has one (a plain file, never a link).
pub(crate) fn lesson_steps(m: &Module, l: &Lesson) -> Option<PathBuf> {
    let p = steps_file(m, l);
    fs::symlink_metadata(&p)
        .is_ok_and(|md| md.is_file())
        .then_some(p)
}

/// Problems with the lesson's steps file: one on a lesson that isn't a
/// terminal lesson (steps are typed in a terminal), and one that isn't a
/// plain file.
pub(crate) fn problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let file = steps_file(m, l);
    let mut out = misplaced(m, l);
    let Ok(md) = fs::symlink_metadata(&file) else {
        return out;
    };
    let mut push = |message: String| {
        out.push(Diagnostic {
            file: file.clone(),
            line: None,
            message,
        })
    };
    if !md.is_file() {
        push("a solution's steps must be a plain file (not a folder or a link)".into());
    }
    if l.work_area != WorkArea::Terminal {
        push("solution steps are only for terminal lessons, whose learner types commands".into());
    }
    out
}

/// A `solutions/<chapter>/<name>.steps.sh` with no lesson folder `<name>`
/// in that chapter: a typo would otherwise leave its lesson unsolved.
pub(crate) fn stray_steps(m: &Module) -> Vec<Diagnostic> {
    let mut found: Vec<(String, String, PathBuf)> = Vec::new();
    let Ok(chapters) = fs::read_dir(m.root.join("solutions")) else {
        return vec![];
    };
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
            if let Some(lesson) = name.strip_suffix(STEPS_SUFFIX).filter(|s| !s.is_empty()) {
                found.push((chapter.clone(), lesson.to_string(), e.path()));
            }
        }
    }
    found.sort();
    found
        .into_iter()
        .filter(|(chapter, lesson, _)| {
            !m.lessons()
                .any(|l| &l.chapter_dir == chapter && &l.lesson_dir == lesson)
        })
        .map(|(chapter, lesson, file)| Diagnostic {
            file,
            line: None,
            message: format!(
                "no lesson folder {chapter}/{lesson} for these steps — name them after the lesson's folder"
            ),
        })
        .collect()
}

/// A `*.steps.sh` inside the lesson's solution folder: it would be laid
/// over the working copy as a file, never run.
fn misplaced(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let sol = crate::validate::solution_dir(m, l);
    let Ok(entries) = fs::read_dir(&sol) else {
        return vec![];
    };
    let mut out: Vec<Diagnostic> = entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(STEPS_SUFFIX))
        .map(|e| Diagnostic {
            file: e.path(),
            line: None,
            message: format!(
                "solution steps go beside the solution folder, in solutions/{}/{}{STEPS_SUFFIX}: inside it they're laid over the working copy as a file",
                l.chapter_dir, l.lesson_dir
            ),
        })
        .collect();
    out.sort_by(|a, b| a.file.cmp(&b.file));
    out
}
