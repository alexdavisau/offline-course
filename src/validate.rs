//! Module validation: every lesson's check must fail on the starter and pass on the solution.

use std::fs;
use std::path::{self, Path, PathBuf};

use crate::check::answer::{parse_answers_file, ANSWERS_FILE};
use crate::check::exec::Exec;
use crate::check::files::{safe_join, safe_join_existing};
use crate::check::{run_check, CheckContext, CheckOutcome, CheckSpec};
use crate::diag::Diagnostic;
use crate::image::{alt_text, image_ref, lesson_image, AssetProblem, ImageRef};
use crate::module::{load_module, os_blocks, Lesson, Module, WorkArea};
use crate::nvim::NvimConfig;

pub(crate) mod modes;
pub(crate) mod should_fail;
pub(crate) mod steps;
pub use modes::MODES_SUFFIX;
pub use should_fail::SHOULD_FAIL_SUFFIX;
pub use steps::STEPS_SUFFIX;

pub struct ValidationReport {
    pub module_id: Option<String>,
    pub lessons_checked: usize,
    /// Should-fail answers run through their lesson's check (each must
    /// fail): AUTHORING section 9.
    pub should_fail_checked: usize,
    pub diagnostics: Vec<Diagnostic>,
    /// Not problems: what this build couldn't check (no `local` feature).
    pub notes: Vec<String>,
    /// Why some lessons' checks weren't run at all: a downloaded module's
    /// code-running checks, which only the app runs, once the person has
    /// trusted the module ([`downloaded_refusal`]). The CLI exits 2.
    pub refused: Option<String>,
}

/// Whether this build can run the lesson's check against its starter and
/// solution. A build without `local` runs no code, so a `command` or
/// `sql_rows` check would "fail" for that reason alone.
fn can_run_here(l: &Lesson) -> bool {
    cfg!(feature = "local") || (!l.check.runs_code() && l.setup.is_none())
}

/// Whether the lesson runs any of its module's code when checked: a
/// code-running check, or a setup (AUTHORING section 8.1.1).
fn runs_module_code(l: &Lesson) -> bool {
    l.check.runs_code() || l.setup.is_some()
}

/// The lesson's setup run in `work` (a fresh copy of its starters), as
/// `validate`'s problem text.
fn set_up(m: &Module, l: &Lesson, work: &Path) -> Result<(), String> {
    crate::setup::run_setup(m, l, work).map_err(|e| format!("setup fails: {e}"))
}

fn io_failure(msg: String) -> CheckOutcome {
    CheckOutcome {
        passed: false,
        failures: vec![msg],
        criteria: None,
        unhinted: None,
    }
}

/// Whether the starter path `name` passes through a symbolic link inside
/// the lesson folder (the file itself or a folder above it). The lesson
/// folder itself is trusted. A starter is copied as it is, so a link could
/// copy in a file from anywhere on the computer.
fn starter_is_linked(l: &Lesson, name: &str) -> bool {
    let Ok(src) = safe_join(&l.dir, name) else {
        return false; // reported as a path outside the lesson
    };
    let mut cur = l.dir.clone();
    for c in src.strip_prefix(&l.dir).unwrap_or(&src).components() {
        cur.push(c);
        match fs::symlink_metadata(&cur) {
            Ok(m) if m.file_type().is_symlink() => return true,
            Ok(_) => {}
            Err(_) => return false,
        }
    }
    false
}

/// The starter files that pass through a symbolic link ([`starter_is_linked`]).
fn linked_starters(l: &Lesson) -> Vec<&str> {
    l.editable
        .iter()
        .map(String::as_str)
        .filter(|name| starter_is_linked(l, name))
        .collect()
}

fn linked_starter_message(name: &str) -> String {
    format!(
        "editable file \"{name}\" goes through a symbolic link: a starter must be a plain file in the lesson folder"
    )
}

/// Copies the lesson's editable files into `work`; missing ones are skipped.
/// A starter that goes through a symbolic link is refused, and nothing is
/// copied.
pub(crate) fn copy_starter(l: &Lesson, work: &Path) -> std::io::Result<()> {
    if let Some(name) = linked_starters(l).first() {
        return Err(std::io::Error::other(format!(
            "starter {name} goes through a symbolic link"
        )));
    }
    for name in &l.editable {
        let src = safe_join(&l.dir, name).map_err(std::io::Error::other)?;
        if !src.is_file() {
            continue;
        }
        let dest = safe_join(work, name).map_err(std::io::Error::other)?;
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src, &dest)?;
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path, skip_answer: bool) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        let dest = safe_join(to, &name.to_string_lossy()).map_err(std::io::Error::other)?;
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest, false)?;
        } else if !(skip_answer && (name == "answer.txt" || name == REMOVED_FILE)) {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// Calls `f` with a context of absolute paths for `work`, as checks and Run
/// expect, with Python and SQL run by `exec` (this build's default, or the
/// server's sandbox).
pub fn with_context_exec<R>(
    m: &Module,
    l: &Lesson,
    work: &Path,
    answer: Option<&str>,
    answers: Option<&[String]>,
    exec: &dyn Exec,
    f: impl FnOnce(&CheckContext) -> R,
) -> Result<R, String> {
    let abs = |p: &Path| path::absolute(p).map_err(|e| format!("cannot resolve path: {e}"));
    let (module_dir, lesson_dir, work_dir) = (abs(&m.root)?, abs(&l.dir)?, abs(work)?);
    Ok(f(&CheckContext {
        module_dir: &module_dir,
        lesson_dir: &lesson_dir,
        work_dir: &work_dir,
        answer,
        answers,
        nvim_lesson: l.nvim_config == NvimConfig::Lesson,
        exec,
    }))
}

/// Runs the lesson's check against `work` with absolute paths throughout.
/// `answers` of `None` lets an `answers` check read the working copy's file.
pub(crate) fn run_in(
    m: &Module,
    l: &Lesson,
    work: &Path,
    answer: Option<&str>,
    answers: Option<&[String]>,
) -> CheckOutcome {
    run_in_with(
        m,
        l,
        work,
        answer,
        answers,
        crate::check::exec::default_exec(),
    )
}

/// [`run_in`] with Python and SQL run by `exec`.
pub fn run_in_with(
    m: &Module,
    l: &Lesson,
    work: &Path,
    answer: Option<&str>,
    answers: Option<&[String]>,
    exec: &dyn Exec,
) -> CheckOutcome {
    with_context_exec(m, l, work, answer, answers, exec, |ctx| {
        run_check(&l.check, ctx)
    })
    .unwrap_or_else(io_failure)
}

/// Why `trainer check` ran nothing.
#[derive(Debug)]
pub enum CheckRefused {
    /// The module doesn't load; printed like `validate` prints them.
    Load(Vec<Diagnostic>),
    /// A usage problem or a refusal, as one line.
    Refused(String),
}

/// Where a module's code came from, when it is code from elsewhere.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Elsewhere {
    /// The local app's downloads, `<data>/modules/<id>@<version>`.
    Download,
    /// The server's imported courses, `<data>/courses/<id>/<version>` (Plan 2e, E4).
    Import,
}

/// `p` made absolute and with `.` and `..` resolved by name, never
/// following a link: the path as typed, so a linked `courses` folder
/// still reads as `courses`.
fn lexical(p: &Path) -> PathBuf {
    use std::path::Component;
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// Where the folder `root` sits, by its names alone: in a data folder's
/// downloads (`modules/<id>@<version>`), its imported courses
/// (`courses/<id>/<version>`), or a staging folder under either
/// (`modules/.staging-*`, `courses/.staging-*`), which holds unvetted code
/// from elsewhere while an install runs or after one was cut short, or a
/// version folder start-up moved aside (`courses/.orphan-*`).
/// Folder names compare case-insensitively, as macOS folders do.
fn elsewhere_at(root: &Path, m: &Module) -> Option<Elsewhere> {
    let name = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let is = |p: Option<&Path>, want: &str| p.is_some_and(|p| name(p).eq_ignore_ascii_case(want));
    let parent = root.parent();
    if name(root).starts_with(crate::module::ORPHAN_PREFIX) && is(parent, "courses") {
        return Some(Elsewhere::Import);
    }
    if name(root).starts_with(".staging-") {
        if is(parent, "courses") {
            return Some(Elsewhere::Import);
        }
        if is(parent, "modules") {
            return Some(Elsewhere::Download);
        }
    }
    if is(Some(root), &format!("{}@{}", m.id, m.version)) && is(parent, "modules") {
        return Some(Elsewhere::Download);
    }
    if is(Some(root), &m.version)
        && is(parent, &m.id)
        && is(parent.and_then(Path::parent), "courses")
    {
        return Some(Elsewhere::Import);
    }
    None
}

/// Whether the module sits in a data folder's downloads,
/// `<data>/modules/<id>@<version>`, where the local app keeps modules it
/// downloaded from a server, in its imported courses,
/// `<data>/courses/<id>/<version>`, where the server keeps courses
/// uploaded or fetched from GitHub, or in a staging folder under either
/// ([`elsewhere_at`]). The path is tested both as typed and with links
/// resolved, so a link on either side can't hide where the code came from.
fn elsewhere(m: &Module) -> Option<Elsewhere> {
    let typed = lexical(&m.root);
    let real = fs::canonicalize(&m.root).unwrap_or_else(|_| typed.clone());
    elsewhere_at(&typed, m).or_else(|| elsewhere_at(&real, m))
}

/// Whether the module's code came from elsewhere ([`elsewhere`]).
fn is_downloaded(m: &Module) -> bool {
    elsewhere(m).is_some()
}

/// Why `trainer check` and `validate` don't run a downloaded or imported
/// module's code-running checks. Neither can ask for trust or reads the
/// trust record: only the app runs a download's code, once the person has
/// trusted the module, and only the server's sandbox runs an import's.
fn downloaded_refusal(m: &Module) -> String {
    match elsewhere(m) {
        Some(Elsewhere::Import) => format!(
            "{} is a course imported into a server, so its checks are code from elsewhere: trainer check and validate don't run them. The server runs them only in its sandbox",
            m.root.display()
        ),
        _ => format!(
            "{} was downloaded from a server, so its checks are code from elsewhere: trainer check and validate don't run them. Open the lesson in the app, which asks you to trust the module first",
            m.root.display()
        ),
    }
}

/// `trainer check`: runs one lesson's check on the folder `work` exactly as
/// the app's **Check** does (the same [`with_context_exec`], so the same
/// `MODULE_DIR`, `LESSON_DIR`, `WORK_DIR` and Neovim sandbox), for authors
/// trying their checks on correct variants and mistakes. It never touches a
/// data folder, a progress store or the network, and never copies starters.
///
/// `answer` is an answer lesson's answer; without it, the folder's
/// `answer.txt` is read, as the app reads the working copy. An answers
/// lesson reads `answers.toml` from the folder.
///
/// Refused, as the app refuses: a code-running check in a build without
/// `local` (the server build), and a code-running check of a downloaded
/// module, which the app runs only once the person has trusted it.
/// `trainer check` can't ask and doesn't read the trust record, so it never
/// runs a downloaded module's code.
pub fn check_lesson(
    root: &Path,
    key: &str,
    work: &Path,
    answer: Option<&str>,
) -> Result<CheckOutcome, CheckRefused> {
    let m = load_module(root).map_err(CheckRefused::Load)?;
    let Some(l) = m.lesson(key) else {
        return Err(CheckRefused::Refused(format!(
            "{} has no lesson with key \"{key}\"",
            m.id
        )));
    };
    if !work.is_dir() {
        return Err(CheckRefused::Refused(format!(
            "{} isn't a folder: make the working copy first (copy the lesson's starter files into it)",
            work.display()
        )));
    }
    if l.check.runs_code() && !cfg!(feature = "local") {
        return Err(CheckRefused::Refused(
            crate::process::LOCAL_ONLY.to_string(),
        ));
    }
    if l.check.runs_code() && is_downloaded(&m) {
        return Err(CheckRefused::Refused(downloaded_refusal(&m)));
    }
    let saved = || fs::read_to_string(work.join("answer.txt")).ok();
    let answer = match answer {
        Some(a) => Some(a.to_string()),
        None if l.work_area.keeps_answer() => saved(),
        None => None,
    };
    Ok(run_in(&m, l, work, answer.as_deref(), None))
}

/// Why `trainer start` made no working copy.
#[derive(Debug)]
pub enum StartError {
    /// Nothing was run: the module doesn't load, a usage problem or a
    /// refusal (as `trainer check`'s).
    Refused(CheckRefused),
    /// The starters were copied but the setup failed; the folder is left
    /// as the setup left it, for the author to look at.
    Setup(String),
}

/// `trainer start`: makes the lesson's working copy in `work`, a new or
/// empty folder, as the app does when the lesson first opens: its starter
/// files, then its setup (AUTHORING section 8.1.1). For authors trying a
/// check with `trainer check`, which itself copies nothing. A downloaded or
/// imported module's setup is code from elsewhere, so it is refused, as
/// `trainer check` refuses its checks.
pub fn start_lesson(root: &Path, key: &str, work: &Path) -> Result<(), StartError> {
    let refused = |msg: String| StartError::Refused(CheckRefused::Refused(msg));
    let m = load_module(root).map_err(|d| StartError::Refused(CheckRefused::Load(d)))?;
    let Some(l) = m.lesson(key) else {
        return Err(refused(format!(
            "{} has no lesson with key \"{key}\"",
            m.id
        )));
    };
    if l.setup.is_some() && !cfg!(feature = "local") {
        return Err(refused(crate::process::LOCAL_ONLY.to_string()));
    }
    if l.setup.is_some() && is_downloaded(&m) {
        return Err(refused(downloaded_refusal(&m)));
    }
    match fs::read_dir(work) {
        Ok(mut entries) => {
            if entries.next().is_some() {
                return Err(refused(format!(
                    "{} isn't empty: give a new or empty folder",
                    work.display()
                )));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(work)
                .map_err(|e| refused(format!("cannot make {}: {e}", work.display())))?;
        }
        Err(e) => return Err(refused(format!("cannot read {}: {e}", work.display()))),
    }
    copy_starter(l, work).map_err(|e| refused(format!("cannot copy starter: {e}")))?;
    crate::setup::run_setup(&m, l, work).map_err(StartError::Setup)
}

/// How `validate` runs a lesson's check on a working copy: with this
/// build's own executor ([`Here`]), or in the server's sandbox
/// ([`InSandbox`], `trainer validate --sandbox`).
trait Runner {
    /// Why the lesson's check isn't run this way, if it isn't.
    fn skip(&self, l: &Lesson) -> Option<&'static str>;
    /// The lesson's check on the working copy `work`.
    fn run(
        &self,
        m: &Module,
        l: &Lesson,
        work: &Path,
        answer: Option<&str>,
        answers: Option<&[String]>,
    ) -> CheckOutcome;
    /// The report's notes for the lessons skipped, as (key, reason).
    fn notes(&self, skipped: &[(&str, &str)]) -> Vec<String>;
    /// Whether this runner runs a lesson's setup and steps (programs on
    /// this computer): only the local build's own runners do.
    fn runs_scripts(&self) -> bool {
        cfg!(feature = "local")
    }
    /// Whether a run since the last call was refused and ran nothing (a
    /// busy sandbox), clearing it.
    fn refused(&self) -> bool {
        false
    }
}

/// This build's own executor: natively with `local`, nothing without.
struct Here;

impl Runner for Here {
    fn skip(&self, l: &Lesson) -> Option<&'static str> {
        (!can_run_here(l)).then_some("it needs the local build")
    }

    fn run(
        &self,
        m: &Module,
        l: &Lesson,
        work: &Path,
        answer: Option<&str>,
        answers: Option<&[String]>,
    ) -> CheckOutcome {
        run_in(m, l, work, answer, answers)
    }

    fn notes(&self, skipped: &[(&str, &str)]) -> Vec<String> {
        match skipped.len() {
            0 => vec![],
            1 => vec!["1 lesson not run: it needs the local build".to_string()],
            n => vec![format!("{n} lessons not run: they need the local build")],
        }
    }
}

/// The server's sandbox: a check that runs code runs as the server runs
/// it, on the learner's editable files as bytes, with the lesson folder
/// standing in as the work dir. A check that runs nothing runs as usual.
/// A lesson whose check runs code but can't be done on a server
/// ([`crate::check::runs_on_server`]) is skipped, by name.
#[cfg(feature = "sandbox")]
struct InSandbox<'a> {
    sandbox: &'a std::sync::Arc<crate::sandbox::Sandbox>,
    /// Why the last run that tried the sandbox ran nothing (busy), if it
    /// was refused: read by the vetting runner ([`vet_in_sandbox`]), so a
    /// busy slot never reads as "solution fails" or "starter passes".
    refused: std::sync::Mutex<Option<crate::sandbox::Refusal>>,
}

#[cfg(feature = "sandbox")]
impl<'a> InSandbox<'a> {
    fn new(sandbox: &'a std::sync::Arc<crate::sandbox::Sandbox>) -> Self {
        Self {
            sandbox,
            refused: std::sync::Mutex::new(None),
        }
    }

    /// The refusal of the runs since the last call, clearing it.
    fn take_refusal(&self) -> Option<crate::sandbox::Refusal> {
        self.refused
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
    }
}

#[cfg(feature = "sandbox")]
impl Runner for InSandbox<'_> {
    fn runs_scripts(&self) -> bool {
        false
    }

    fn skip(&self, l: &Lesson) -> Option<&'static str> {
        if l.setup.is_some() {
            return Some("its setup runs a program, which only the local app does");
        }
        if !l.check.runs_code() {
            return None;
        }
        crate::check::runs_on_server(l, true).err()
    }

    fn run(
        &self,
        m: &Module,
        l: &Lesson,
        work: &Path,
        answer: Option<&str>,
        answers: Option<&[String]>,
    ) -> CheckOutcome {
        if !l.check.runs_code() {
            return run_in(m, l, work, answer, answers);
        }
        let files = match editable_files(l, work) {
            Ok(f) => f,
            Err(e) => return io_failure(format!("cannot read the working copy: {e}")),
        };
        let inputs = match crate::sandbox::LessonInputs::new(m, l, files) {
            Ok(i) => i,
            Err(e) => return io_failure(e),
        };
        let exec = crate::sandbox::SandboxExec::new(self.sandbox.clone(), inputs);
        let outcome = run_in_with(m, l, &l.dir, answer, answers, &exec);
        if let Some(r) = exec.refusal() {
            *self.refused.lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
        }
        outcome
    }

    fn notes(&self, skipped: &[(&str, &str)]) -> Vec<String> {
        skipped
            .iter()
            .map(|(key, why)| format!("{key} skipped in the sandbox: {why}"))
            .collect()
    }

    fn refused(&self) -> bool {
        self.take_refusal().is_some()
    }
}

/// The lesson's editable files in `work`, as the server stores a learner's
/// (missing ones left out).
#[cfg(feature = "sandbox")]
pub fn editable_files(l: &Lesson, work: &Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
    let mut out = Vec::new();
    for name in &l.editable {
        let path = safe_join_existing(work, name).map_err(std::io::Error::other)?;
        match fs::read(path) {
            Ok(b) => out.push((name.clone(), b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(out)
}

pub fn run_against_starter(m: &Module, l: &Lesson) -> CheckOutcome {
    starter_with(&Here, m, l)
}

fn starter_with(runner: &dyn Runner, m: &Module, l: &Lesson) -> CheckOutcome {
    let work = match tempfile::tempdir() {
        Ok(t) => t,
        Err(e) => return io_failure(format!("cannot create temp dir: {e}")),
    };
    if let Err(e) = copy_starter(l, work.path()) {
        return io_failure(format!("cannot copy starter: {e}"));
    }
    // A failed setup fails this run; the solution's run reports it.
    if let Err(e) = set_up(m, l, work.path()) {
        return io_failure(e);
    }
    // The starter is every box left empty.
    runner.run(m, l, work.path(), Some(""), Some(&[]))
}

/// A solution's list of starter files and folders that the finished work no
/// longer has (AUTHORING §9): one relative path per line, `#` comments and
/// blank lines allowed. The overlay can only add or replace files, so a task
/// that deletes, moves or renames a starter file says so here.
pub const REMOVED_FILE: &str = ".removed";

/// A lesson's `solutions/<chapter>/<lesson>/` folder.
pub(crate) fn solution_dir(m: &Module, l: &Lesson) -> PathBuf {
    m.root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir)
}

/// The solution's `.removed` list, read and checked against the lesson.
#[derive(Debug, Default)]
pub(crate) struct Removed {
    /// The usable entries, as relative paths with `.` parts dropped.
    pub paths: Vec<PathBuf>,
    /// Problems, each with its 1-based line in `.removed` where there is one.
    pub problems: Vec<(Option<usize>, String)>,
}

impl Removed {
    /// Whether the starter path `rel` (an `editable` entry) is removed, by
    /// itself or with a folder that holds it.
    pub fn covers(&self, rel: &str) -> bool {
        safe_join(Path::new(""), rel).is_ok_and(|p| self.paths.iter().any(|r| p.starts_with(r)))
    }
}

/// Reads `sol/.removed`, if there is one. A listed path must stay inside the
/// working copy, must not be `.removed` itself, must be in the starter (an
/// `editable` file, or a folder holding one), and must not also be in the
/// solution, whose copy the deletion would remove.
pub(crate) fn removed_list(l: &Lesson, sol: &Path) -> Removed {
    let mut out = Removed::default();
    let text = match fs::read_to_string(sol.join(REMOVED_FILE)) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return out,
        Err(e) => {
            out.problems
                .push((None, format!("{REMOVED_FILE} can't be read: {e}")));
            return out;
        }
    };
    let starter: Vec<PathBuf> = l
        .editable
        .iter()
        .filter_map(|e| safe_join(Path::new(""), e).ok())
        .collect();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut problem = |msg: String| out.problems.push((Some(i + 1), msg));
        let rel = match safe_join(Path::new(""), line) {
            Ok(p) => p,
            Err(e) => {
                problem(format!("{e} — list paths inside the working copy"));
                continue;
            }
        };
        if rel.as_os_str().is_empty() {
            problem(format!(
                "\"{line}\" names the whole working copy — list the starter files or folders that are gone"
            ));
        } else if rel == Path::new(REMOVED_FILE) {
            problem(format!("{REMOVED_FILE} can't list itself"));
        } else if !starter.iter().any(|s| s.starts_with(&rel)) {
            problem(format!(
                "{line} isn't in the starter — only an editable file, or a folder holding one, can be removed"
            ));
        } else if fs::symlink_metadata(sol.join(&rel)).is_ok() {
            // Deleting runs after the overlay, so it would delete the
            // solution's own file (or the files in the solution's folder).
            problem(format!(
                "{line} is also in the solution — removing it would delete the solution's own copy; keep it in one place only"
            ));
        } else {
            out.paths.push(rel);
        }
    }
    out
}

/// Deletes the removed paths from `work`. A path that is already gone is fine.
fn apply_removed(work: &Path, removed: &Removed) -> std::io::Result<()> {
    for rel in &removed.paths {
        let p = safe_join_existing(work, &rel.to_string_lossy()).map_err(std::io::Error::other)?;
        match fs::symlink_metadata(&p) {
            Ok(md) if md.is_dir() => fs::remove_dir_all(&p)?,
            Ok(_) => fs::remove_file(&p)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// `.removed` problems as diagnostics at that file's own lines.
fn removed_problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let sol = solution_dir(m, l);
    let file = sol.join(REMOVED_FILE);
    removed_list(l, &sol)
        .problems
        .into_iter()
        .map(|(line, message)| Diagnostic {
            file: file.clone(),
            line,
            message,
        })
        .collect()
}

pub fn run_against_solution(m: &Module, l: &Lesson) -> Result<CheckOutcome, String> {
    solution_with(&Here, m, l)
}

/// The executor [`run_against_solution_with`] makes for the copied
/// working folder, or why the check couldn't be set up.
pub type ExecFor<'a> = dyn Fn(&Path) -> Result<Box<dyn Exec>, String> + 'a;

/// [`run_against_solution`] with Python and SQL run by the executor
/// `exec_for` makes for the copied working folder (the local app's preview,
/// whose check scripts run in the built-in Python). A setup failure fails
/// the check with its reason.
pub fn run_against_solution_with(
    m: &Module,
    l: &Lesson,
    exec_for: &ExecFor<'_>,
) -> Result<CheckOutcome, String> {
    solution_with(&WithExec(exec_for), m, l)
}

struct WithExec<'a, 'b>(&'a ExecFor<'b>);

impl Runner for WithExec<'_, '_> {
    fn skip(&self, _: &Lesson) -> Option<&'static str> {
        None
    }

    fn run(
        &self,
        m: &Module,
        l: &Lesson,
        work: &Path,
        answer: Option<&str>,
        answers: Option<&[String]>,
    ) -> CheckOutcome {
        match (self.0)(work) {
            Ok(exec) => run_in_with(m, l, work, answer, answers, exec.as_ref()),
            Err(why) => CheckOutcome::from_failures(vec![why]),
        }
    }

    fn notes(&self, _: &[(&str, &str)]) -> Vec<String> {
        Vec::new()
    }
}

fn solution_with(runner: &dyn Runner, m: &Module, l: &Lesson) -> Result<CheckOutcome, String> {
    // A choice lesson's key is in the lesson itself: no solutions folder.
    if let Some(key) = l.check.choice_key() {
        let work = tempfile::tempdir().map_err(|e| format!("cannot create temp dir: {e}"))?;
        copy_starter(l, work.path()).map_err(|e| format!("cannot copy starter: {e}"))?;
        return Ok(runner.run(m, l, work.path(), None, Some(&key)));
    }
    let sol = solution_dir(m, l);
    // A task that only changes modes may have no solution files at all.
    let has_modes = fs::symlink_metadata(modes::modes_file(m, l)).is_ok();
    // Steps only (a Git task's commands) is a whole solution too.
    let steps = steps::lesson_steps(m, l).filter(|_| l.work_area == WorkArea::Terminal);
    if !sol.is_dir() && !has_modes && steps.is_none() {
        return Err(format!(
            "no solution in solutions/{}/{}/",
            l.chapter_dir, l.lesson_dir
        ));
    }
    let work = tempfile::tempdir().map_err(|e| format!("cannot create temp dir: {e}"))?;
    copy_starter(l, work.path()).map_err(|e| format!("cannot copy starter: {e}"))?;
    set_up(m, l, work.path())?;
    if sol.is_dir() {
        copy_tree(&sol, work.path(), true).map_err(|e| format!("cannot copy solution: {e}"))?;
    }
    apply_removed(work.path(), &removed_list(l, &sol))
        .map_err(|e| format!("cannot apply {REMOVED_FILE}: {e}"))?;
    // Only the scratch copy: a learner's working copy is never chmodded.
    modes::apply(work.path(), &modes::lesson_modes(m, l)).map_err(|e| {
        format!(
            "cannot apply solutions/{}/{}{MODES_SUFFIX}: {e}",
            l.chapter_dir, l.lesson_dir
        )
    })?;
    if let Some(script) = &steps {
        let text = fs::read_to_string(script)
            .map_err(|e| format!("cannot read the solution steps: {e}"))?;
        crate::setup::run_steps(m, l, work.path(), &text).map_err(|e| {
            format!(
                "solution steps solutions/{}/{}{STEPS_SUFFIX}: {e}",
                l.chapter_dir, l.lesson_dir
            )
        })?;
    }
    let answer = fs::read_to_string(sol.join("answer.txt"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    // An `answers` lesson reads the copied `answers.toml` itself.
    Ok(runner.run(m, l, work.path(), Some(&answer), None))
}

/// One should-fail answer run through the lesson's check, on a fresh
/// copy of the starter with the answer, boxes or files it gives (AUTHORING
/// section 9). `Err` when the copy couldn't be set up.
fn should_fail_with(
    runner: &dyn Runner,
    m: &Module,
    l: &Lesson,
    e: &should_fail::Entry,
) -> Result<CheckOutcome, String> {
    use should_fail::Input;
    let work = tempfile::tempdir().map_err(|e| format!("cannot create temp dir: {e}"))?;
    copy_starter(l, work.path()).map_err(|e| format!("cannot copy starter: {e}"))?;
    set_up(m, l, work.path())?;
    Ok(match &e.input {
        Input::Answer(a) => runner.run(m, l, work.path(), Some(a), None),
        Input::Answers(boxes) => runner.run(m, l, work.path(), None, Some(boxes)),
        Input::Files(files) => {
            for (rel, text) in files {
                let dest = safe_join(work.path(), &rel.to_string_lossy())?;
                if let Some(parent) = dest.parent() {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("cannot write {}: {e}", rel.display()))?;
                }
                fs::write(&dest, text)
                    .map_err(|e| format!("cannot write {}: {e}", rel.display()))?;
            }
            if let Some(text) = &e.steps {
                crate::setup::run_steps(m, l, work.path(), text)
                    .map_err(|e| format!("its steps didn't run: {e}"))?;
            }
            runner.run(m, l, work.path(), Some(""), None)
        }
    })
}

/// 1-based line of the `editable` assignment in the lesson file, if any.
fn editable_line(l: &Lesson) -> Option<usize> {
    let text = fs::read_to_string(&l.file).ok()?;
    text.lines()
        .position(|line| {
            line.trim_start()
                .strip_prefix("editable")
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        })
        .map(|i| i + 1)
}

/// Editable files with no starter in the lesson folder. An answer lesson's
/// `answer.txt` is written from the learner's answer, so it needs none.
fn missing_starters(l: &Lesson) -> Vec<&str> {
    l.editable
        .iter()
        .filter(|name| !(l.work_area.keeps_answer() && name.as_str() == "answer.txt"))
        .filter(|name| !safe_join(&l.dir, name).is_ok_and(|p| p.is_file()))
        .map(String::as_str)
        .collect()
}

/// Every chapter ends in a project (design §3.7). This is an authoring rule,
/// so it lives here rather than in the loader: a chapter still being written,
/// or reloaded by `--watch`, keeps loading before its project exists.
fn missing_projects(m: &Module) -> Vec<Diagnostic> {
    m.chapters
        .iter()
        .filter_map(|c| c.lessons.last())
        .filter(|l| !l.project && l.work_area != WorkArea::Story)
        .map(|l| Diagnostic {
            file: l.file.clone(),
            line: Some(l.project_line),
            message: "the last lesson in a chapter must be a project (set `project = true`)".into(),
        })
        .collect()
}

/// Problems with the lesson's Markdown images (design §3.10): each must have
/// alt text and be a PNG, WebP or JPEG of at most 1 MB in the module's
/// `assets/` folder. Reported at the image's line in `lesson.md`.
fn image_problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let md = &l.body_md;
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(md, opts).into_offset_iter();
    let mut out = Vec::new();
    while let Some((e, range)) = events.next() {
        let Event::Start(Tag::Image { dest_url, .. }) = e else {
            continue;
        };
        let alt = alt_text(&mut events.by_ref().map(|(e, _)| e));
        let line = l.body_line + md[..range.start].matches('\n').count();
        let mut push = |message: String| {
            out.push(Diagnostic {
                file: l.file.clone(),
                line: Some(line),
                message,
            })
        };
        if alt.nested {
            push(format!(
                "image `{dest_url}`: images can't be nested in alt text — write the alt as plain words"
            ));
        }
        let alt = alt.text;
        if alt.trim().is_empty() {
            push(format!(
                "image `{dest_url}` has no alt text — describe it in the brackets: ![what it shows]({dest_url})"
            ));
        }
        match image_ref(&dest_url) {
            ImageRef::Remote => push(format!(
                "image `{dest_url}` is a URL — lessons work offline, so put the file in the module's assets/ folder and write assets/<file>"
            )),
            ImageRef::Outside => push(format!(
                "image `{dest_url}` must be a file directly in the module's assets/ folder, written assets/<file>"
            )),
            ImageRef::BadName(name) => push(format!(
                "image file name `{name}` must use only letters, digits, `.`, `-` and `_` (and not start with `.`)"
            )),
            ImageRef::Asset(name) => match lesson_image(&m.root, name) {
                Ok(_) => {}
                Err(AssetProblem::Missing) => {
                    push(format!("image assets/{name} doesn't exist in the module's assets/ folder"))
                }
                Err(AssetProblem::Disallowed(msg)) => push(format!("image {msg}")),
                Err(AssetProblem::TooLarge) => push(format!(
                    "image assets/{name} is bigger than 1 MB — shrink it or save it as WebP or JPEG"
                )),
                Err(AssetProblem::WrongCase(real)) => push(format!(
                    "image assets/{name} doesn't match the file's name, assets/{real} — names are case-sensitive on Linux, so write it exactly"
                )),
            },
        }
    }
    out
}

/// The link schemes a lesson may use (Plan 2e, "Imported markdown"):
/// anything else, `javascript:`, `data:` and `vbscript:` among them, is
/// refused by validation and shown as plain text by the renderer. A link
/// with no scheme (relative, `#…` or `//host/…`) passes here; the lesson
/// page shows those as plain text too (`web/links.js`).
pub const LINK_SCHEMES: [&str; 3] = ["https", "http", "mailto"];

/// The scheme of the link `dest` if it isn't one of [`LINK_SCHEMES`]
/// (lower case), read as a browser reads it: tabs and newlines anywhere are
/// dropped and leading spaces and control characters trimmed, so
/// `java\tscript:` is `javascript`. `None` for an allowed link.
pub fn refused_link_scheme(dest: &str) -> Option<String> {
    let cleaned: String = dest
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    // A scheme is a letter, then letters, digits, `+`, `-` or `.`, then
    // `:`, before any `/`, `?` or `#`.
    let end = cleaned.find([':', '/', '?', '#'])?;
    if !cleaned[end..].starts_with(':') {
        return None;
    }
    let scheme = cleaned[..end].to_ascii_lowercase();
    let well_formed = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    // Anything else before a `:` isn't a scheme to a browser either, but
    // fail closed: refuse it rather than guess.
    if well_formed && LINK_SCHEMES.contains(&scheme.as_str()) {
        return None;
    }
    Some(scheme)
}

/// Links in the lesson's Markdown whose scheme isn't allowed
/// ([`refused_link_scheme`]), each at its line in `lesson.md`.
fn link_problems(l: &Lesson) -> Vec<Diagnostic> {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let md = &l.body_md;
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    Parser::new_ext(md, opts)
        .into_offset_iter()
        .filter_map(|(e, range)| {
            let Event::Start(Tag::Link { dest_url, .. }) = e else {
                return None;
            };
            let scheme = refused_link_scheme(&dest_url)?;
            Some(Diagnostic {
                file: l.file.clone(),
                line: Some(l.body_line + md[..range.start].matches('\n').count()),
                message: format!(
                    "link `{dest_url}` uses the `{scheme}:` scheme, which a lesson can't: only https:, http: and mailto: links work"
                ),
            })
        })
        .collect()
}

/// Setup lessons (design section 3.4): the body's OS blocks
/// ([`os_blocks`]), each at its line, and a `needs_setup` that names no
/// other lesson of the module.
fn setup_problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let at = |line: usize, message: String| Diagnostic {
        file: l.file.clone(),
        line: Some(line),
        message,
    };
    let mut out: Vec<Diagnostic> = os_blocks(&l.body_md)
        .problems
        .into_iter()
        .map(|(i, message)| at(l.body_line + i, message))
        .collect();
    if let Some(k) = &l.needs_setup {
        let problem = if *k == l.key {
            Some(format!(
                "`needs_setup` names \"{k}\": a lesson can't be its own setup lesson"
            ))
        } else if m.lesson(k).is_none() {
            Some(format!(
                "`needs_setup` names \"{k}\", but there is no lesson \"{k}\" in this module"
            ))
        } else {
            None
        };
        out.extend(problem.map(|p| at(l.needs_setup_line, p)));
    }
    out
}

/// Problems with an `answers` lesson's `solutions/…/answers.toml`, reported
/// at that file's own line, and a `choice` lesson's stray one (its key is in
/// the lesson, so the two could disagree). The flag says whether running the
/// solution is pointless (no file, or one that can't be read).
fn answers_solution_problem(m: &Module, l: &Lesson) -> Option<(Diagnostic, bool)> {
    let rel = format!(
        "solutions/{}/{}/{ANSWERS_FILE}",
        l.chapter_dir, l.lesson_dir
    );
    if matches!(l.check, CheckSpec::Choice { .. }) {
        let file = m.root.join(&rel);
        return fs::symlink_metadata(&file).is_ok().then(|| {
            let message = format!("{rel} isn't used: a choice lesson's key is in the lesson");
            (
                Diagnostic {
                    file,
                    line: None,
                    message,
                },
                false,
            )
        });
    }
    // Answers-only from here: only an `answers` lesson's solution is a file.
    let CheckSpec::Answers { items } = &l.check else {
        return None;
    };
    let sol_dir = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    if !sol_dir.is_dir() {
        return None; // reported as "no solution in …"
    }
    let file = m.root.join(&rel);
    let text = match fs::read_to_string(&file) {
        Ok(t) => t,
        Err(_) => {
            return Some((
                Diagnostic {
                    file: l.file.clone(),
                    line: None,
                    message: format!(
                    "no {rel} — an answers lesson's solution is answers = [\"…\", …], one per box"
                ),
                },
                true,
            ))
        }
    };
    match parse_answers_file(&text) {
        Err(e) => Some((
            Diagnostic {
                file,
                line: e.line,
                message: e.reason,
            },
            true,
        )),
        Ok(a) if a.len() > items.len() => {
            let line = text
                .lines()
                .position(|x| x.trim_start().starts_with("answers"))
                .map(|i| i + 1);
            Some((
                Diagnostic {
                    file,
                    line,
                    message: format!(
                        "{} answers, but the lesson has {} boxes — one answer per box, in order",
                        a.len(),
                        items.len()
                    ),
                },
                false,
            ))
        }
        Ok(_) => None,
    }
}

/// The checks of [`validate_module`] that run nothing: editable files have
/// starters, images are sound, links use an allowed scheme, OS blocks and
/// `needs_setup` are sound, checks are well formed and an answers
/// solution parses. A downloaded module gets only these (design §3.12:
/// its checks, starters and solutions are code from elsewhere).
pub fn static_problems(m: &Module) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for l in m.lessons() {
        for name in missing_starters(l) {
            out.push(Diagnostic {
                file: l.file.clone(),
                line: editable_line(l),
                message: format!(
                    "editable file \"{name}\" has no starter file in the lesson folder"
                ),
            });
        }
        for name in linked_starters(l) {
            out.push(Diagnostic {
                file: l.file.clone(),
                line: editable_line(l),
                message: linked_starter_message(name),
            });
        }
        out.extend(image_problems(m, l));
        out.extend(link_problems(l));
        out.extend(setup_problems(m, l));
        for msg in l.check.problems() {
            out.push(Diagnostic {
                file: l.file.clone(),
                line: Some(l.check_line),
                message: msg,
            });
        }
        out.extend(answers_solution_problem(m, l).map(|(d, _)| d));
        out.extend(removed_problems(m, l));
        out.extend(modes::problems(m, l));
        out.extend(steps::problems(m, l));
        out.extend(module_path_problems(m, l));
        if let Some(story) = &l.story {
            out.extend(crate::story::check::story_problems(l, story));
        }
    }
    out
}

/// The module files a lesson names relative to its folder: each `python`
/// check's `script` and each seed (`sql_rows`, `[run] sql`), as `(key,
/// value)`.
fn module_paths(l: &Lesson) -> Vec<(&'static str, &str)> {
    fn walk<'a>(c: &'a CheckSpec, out: &mut Vec<(&'static str, &'a str)>) {
        match c {
            CheckSpec::Python { script, .. } => out.push(("script", script)),
            CheckSpec::SqlRows { seed, .. } => out.push(("seed", seed)),
            CheckSpec::Criteria { items } => items.iter().for_each(|i| walk(&i.check, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(&l.check, &mut out);
    if let Some(seed) = l.run.as_ref().and_then(|r| r.seed.as_deref()) {
        out.push(("seed", seed));
    }
    out
}

/// A script or seed that leaves the module, reaches into `solutions/`
/// ([`crate::check::module_path`]) or names no file, reported at its own
/// line.
fn module_path_problems(m: &Module, l: &Lesson) -> Vec<Diagnostic> {
    let text = fs::read_to_string(&l.file).unwrap_or_default();
    module_paths(l)
        .into_iter()
        .filter_map(|(key, value)| {
            let e = match crate::check::module_path(&m.root, &l.dir, value) {
                // A check or seed that names no file would only fail.
                Ok(p) if !p.is_file() => format!("{value} isn't a file in the module"),
                Ok(_) => return None,
                Err(e) => e,
            };
            let line = text
                .lines()
                .position(|line| {
                    line.trim_start()
                        .strip_prefix(key)
                        .is_some_and(|rest| rest.trim_start().starts_with('='))
                        && line.contains(&format!("{value:?}"))
                })
                .map(|i| i + 1);
            let message = if e.starts_with(value) {
                format!("{key} {e}")
            } else {
                e
            };
            Some(Diagnostic {
                file: l.file.clone(),
                line,
                message,
            })
        })
        .collect()
}

/// Validates the module at `root`: the static checks, then every lesson's
/// check against its starter and its solution. A downloaded module
/// (`<data>/modules/<id>@<version>`) gets the static checks and the checks
/// that run nothing; its code-running checks are refused, as `trainer
/// check` refuses them (`refused`).
pub fn validate_module(root: &Path) -> ValidationReport {
    validate_with(&Here, root)
}

/// [`validate_module`] with every check that runs code run in `sandbox`,
/// as the server runs it (`trainer validate --sandbox`, the only mode the
/// server image has). A lesson whose check runs code but can't be done on
/// a server is skipped and named in the notes. Blocking: call it inside a
/// tokio runtime's context but off its async workers (the sandbox's runs
/// fail closed without one).
#[cfg(feature = "sandbox")]
pub fn validate_module_sandbox(
    root: &Path,
    sandbox: &std::sync::Arc<crate::sandbox::Sandbox>,
) -> ValidationReport {
    validate_with(&InSandbox::new(sandbox), root)
}

/// How the vetting runner treats a busy sandbox (Plan 2e, E5): it waits
/// `retry` and runs the lesson again, at most `retries` more times.
#[cfg(feature = "sandbox")]
#[derive(Clone, Copy, Debug)]
pub struct BusyPolicy {
    pub retry: std::time::Duration,
    pub retries: u32,
}

#[cfg(feature = "sandbox")]
impl Default for BusyPolicy {
    /// [`crate::sandbox::BUSY_RETRY`], six times.
    fn default() -> Self {
        Self {
            retry: crate::sandbox::BUSY_RETRY,
            retries: 6,
        }
    }
}

/// Why a vetting job stopped when the sandbox stayed busy. It is the
/// server's state, never a problem with the course.
#[cfg(feature = "sandbox")]
pub const STAYED_BUSY: &str = "interrupted: the server stayed busy";

/// Why a vetting job stopped at its deadline. It is the server's state,
/// never a problem with the course.
pub const TOOK_TOO_LONG: &str = "interrupted: took too long";

/// What vetting a staged course in the sandbox found.
#[cfg(feature = "sandbox")]
#[derive(Debug, Default)]
pub struct SandboxVetting {
    /// A starter that passes, a solution that fails.
    pub diagnostics: Vec<Diagnostic>,
    /// Lessons whose check ran on their starter and solution.
    pub lessons_run: usize,
    /// Lessons checked statically only, as (key, why): their check can't
    /// run on a server.
    pub statically_only: Vec<(String, String)>,
}

/// The import vetting runner (Plan 2e): every lesson whose check can run
/// on a server is run against its starter (it must fail) and its solution
/// (it must pass), as [`validate_module_sandbox`] runs them, with every
/// check that runs code inside `sandbox` under no user's quota, one run
/// and so at most one slot at a time. Nothing of the module runs on the
/// host: a check that runs code runs only in the sandbox, and one that runs
/// nothing only reads files. The static checks are the caller's (staging
/// made them). `m` is code from elsewhere (a staging folder), which
/// `validate` refuses to run; this runs it, but only in the sandbox.
///
/// A run refused because every slot stayed busy is retried after
/// `busy.retry`, at most `busy.retries` more times; then vetting stops with
/// [`STAYED_BUSY`], never with a diagnostic about the course. No run
/// starts at or after `until`: vetting stops with [`TOOK_TOO_LONG`] (a
/// run already started ends within its check's timeout). `on_lesson` is
/// called once per lesson done. Blocking: call it inside a tokio runtime's
/// context but off its async workers.
#[cfg(feature = "sandbox")]
pub fn vet_in_sandbox(
    m: &Module,
    sandbox: &std::sync::Arc<crate::sandbox::Sandbox>,
    busy: BusyPolicy,
    until: std::time::Instant,
    on_lesson: &mut dyn FnMut(),
) -> Result<SandboxVetting, String> {
    let runner = InSandbox::new(sandbox);
    let attempt = |run: &dyn Fn() -> Result<CheckOutcome, String>| {
        let mut retries = 0;
        loop {
            let left = until.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return Err(TOOK_TOO_LONG.to_string());
            }
            runner.take_refusal();
            let out = run();
            match runner.take_refusal() {
                None => return Ok(out),
                Some(_) if retries < busy.retries => {
                    retries += 1;
                    std::thread::sleep(busy.retry.min(left));
                }
                Some(_) => return Err(STAYED_BUSY.to_string()),
            }
        }
    };
    let mut out = SandboxVetting::default();
    for l in m.lessons() {
        let diag = |line, message: String| Diagnostic {
            file: l.file.clone(),
            line,
            message,
        };
        if let Some(why) = runner.skip(l) {
            out.statically_only.push((l.key.clone(), why.to_string()));
            on_lesson();
            continue;
        }
        // An answers solution that can't be read: staging refused it already.
        if answers_solution_problem(m, l).is_some_and(|(_, fatal)| fatal) {
            on_lesson();
            continue;
        }
        out.lessons_run += 1;
        if attempt(&|| Ok(starter_with(&runner, m, l)))?.is_ok_and(|o| o.passed) {
            out.diagnostics.push(diag(
                Some(l.check_line),
                "starter already passes — the check can't tell done from not done".into(),
            ));
        }
        match attempt(&|| solution_with(&runner, m, l))? {
            Ok(o) if o.passed => {}
            Ok(o) => {
                let first = o.failures.first().cloned().unwrap_or_default();
                out.diagnostics
                    .push(diag(Some(l.check_line), format!("solution fails: {first}")));
            }
            Err(msg) => out.diagnostics.push(diag(None, msg)),
        }
        on_lesson();
    }
    Ok(out)
}

fn validate_with(runner: &dyn Runner, root: &Path) -> ValidationReport {
    let m = match load_module(root) {
        Ok(m) => m,
        Err(diagnostics) => {
            return ValidationReport {
                module_id: None,
                lessons_checked: 0,
                should_fail_checked: 0,
                diagnostics,
                notes: vec![],
                refused: None,
            }
        }
    };
    let downloaded = is_downloaded(&m);
    let mut diagnostics = Vec::new();
    let mut lessons_checked = 0;
    let mut should_fail_checked = 0;
    // Should-fail answers the busy sandbox turned away, so never run.
    let mut busy = 0;
    let mut skipped: Vec<(&str, &str)> = Vec::new();
    // Lessons whose solution sets modes this system can't (Windows).
    let mut unmoded: Vec<&str> = Vec::new();
    let mut refused = 0;
    for l in m.lessons() {
        lessons_checked += 1;
        let diag = |line, message: String| Diagnostic {
            file: l.file.clone(),
            line,
            message,
        };
        for name in missing_starters(l) {
            diagnostics.push(diag(
                editable_line(l),
                format!("editable file \"{name}\" has no starter file in the lesson folder"),
            ));
        }
        for name in linked_starters(l) {
            diagnostics.push(diag(editable_line(l), linked_starter_message(name)));
        }
        diagnostics.extend(image_problems(&m, l));
        diagnostics.extend(link_problems(l));
        diagnostics.extend(setup_problems(&m, l));
        for msg in l.check.problems() {
            diagnostics.push(diag(Some(l.check_line), msg));
        }
        diagnostics.extend(removed_problems(&m, l));
        diagnostics.extend(modes::problems(&m, l));
        diagnostics.extend(steps::problems(&m, l));
        diagnostics.extend(module_path_problems(&m, l));
        let wrong = should_fail::read(&m, l);
        diagnostics.extend(should_fail::diagnostics(&m, l, &wrong));
        if let Some(why) = runner.skip(l) {
            skipped.push((&l.key, why));
            continue;
        }
        // Solution or should-fail steps are the module's programs too.
        let has_steps =
            steps::lesson_steps(&m, l).is_some() || wrong.entries.iter().any(|e| e.steps.is_some());
        if has_steps && !runner.runs_scripts() {
            skipped.push((
                &l.key,
                "its solution steps run a program, which only the local app does",
            ));
            continue;
        }
        if downloaded && (runs_module_code(l) || has_steps) {
            diagnostics.extend(answers_solution_problem(&m, l).map(|(d, _)| d));
            refused += 1;
            continue;
        }
        if starter_with(runner, &m, l).passed {
            diagnostics.push(diag(
                Some(l.check_line),
                "starter already passes — the check can't tell done from not done".into(),
            ));
        }
        if let Some(d) = answers_solution_problem(&m, l) {
            let fatal = d.1;
            diagnostics.push(d.0);
            if fatal {
                continue;
            }
        }
        if !cfg!(unix) && !modes::lesson_modes(&m, l).entries.is_empty() {
            unmoded.push(&l.key);
        }
        match solution_with(runner, &m, l) {
            Ok(o) if o.passed => {}
            Ok(o) => {
                let first = o.failures.first().cloned().unwrap_or_default();
                diagnostics.push(diag(Some(l.check_line), format!("solution fails: {first}")));
            }
            Err(msg) => diagnostics.push(diag(None, msg)),
        }
        let list = should_fail::list_file(&m, l);
        for e in &wrong.entries {
            let at = |message: String| Diagnostic {
                file: list.clone(),
                line: e.line,
                message,
            };
            runner.refused();
            let outcome = should_fail_with(runner, &m, l, e);
            if runner.refused() {
                // Not a fail: it never ran. Reported as a refusal (exit 2).
                busy += 1;
                continue;
            }
            let o = match outcome {
                Ok(o) => o,
                Err(msg) => {
                    diagnostics.push(at(format!(
                        "should-fail answer \"{}\" not run: {msg}",
                        e.why
                    )));
                    continue;
                }
            };
            should_fail_checked += 1;
            if o.passed {
                diagnostics.push(at(format!(
                    "should-fail answer \"{}\" passes — the check accepts it",
                    e.why
                )));
            } else if let Some(want) = &e.message {
                if !should_fail::messages(&o)
                    .iter()
                    .any(|m| m.contains(want.as_str()))
                {
                    diagnostics.push(at(format!(
                        "should-fail answer \"{}\" fails, but no failure says \"{want}\"",
                        e.why
                    )));
                }
            }
        }
    }
    diagnostics.extend(missing_projects(&m));
    diagnostics.extend(modes::stray_lists(&m));
    diagnostics.extend(should_fail::stray_lists(&m));
    diagnostics.extend(steps::stray_steps(&m));
    let mut notes = runner.notes(&skipped);
    // Not a problem: the lesson still works on a phone, with signal (PWA
    // design section 3.5).
    notes.extend(m.lessons().filter_map(|l| {
        crate::offline::tier::regex_needs_signal(l).map(|why| {
            format!(
                "{}: needs signal on a phone: its regex uses {why}, which the phone can't check the same way",
                l.key
            )
        })
    }));
    notes.extend(unmoded.iter().map(|key| {
        format!(
            "{key}: file modes not set: this system has no Unix file modes, so a check that tests them can fail here"
        )
    }));
    let refused = (refused > 0).then(|| {
        let lessons = match refused {
            1 => "1 lesson's check".to_string(),
            n => format!("{n} lessons' checks"),
        };
        format!("{lessons} not run: {}", downloaded_refusal(&m))
    });
    let busy = (busy > 0).then(|| match busy {
        1 => "1 should-fail answer not run: the sandbox was busy — run validate again".to_string(),
        n => format!("{n} should-fail answers not run: the sandbox was busy — run validate again"),
    });
    let refused = match (refused, busy) {
        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
        (a, b) => a.or(b),
    };
    ValidationReport {
        module_id: Some(m.id.clone()),
        lessons_checked,
        should_fail_checked,
        diagnostics,
        notes,
        refused,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs as [`Here`], but says every run was turned away by a busy
    /// sandbox: a should-fail answer it refused never ran, so it is a
    /// refusal (exit 2), never a problem or a pass.
    struct Busy;

    impl Runner for Busy {
        fn skip(&self, l: &Lesson) -> Option<&'static str> {
            Here.skip(l)
        }
        fn run(
            &self,
            m: &Module,
            l: &Lesson,
            work: &Path,
            answer: Option<&str>,
            answers: Option<&[String]>,
        ) -> CheckOutcome {
            Here.run(m, l, work, answer, answers)
        }
        fn notes(&self, skipped: &[(&str, &str)]) -> Vec<String> {
            Here.notes(skipped)
        }
        fn refused(&self) -> bool {
            true
        }
    }

    #[test]
    fn should_fail_answers_the_busy_sandbox_refused_are_not_run() {
        let r = validate_with(&Busy, Path::new("tests/fixtures_should_fail"));
        assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
        assert_eq!(r.should_fail_checked, 0);
        assert_eq!(
            r.refused.as_deref(),
            Some("5 should-fail answers not run: the sandbox was busy — run validate again")
        );
    }

    /// The mini fixture's editor lesson, with the given starter files.
    fn lesson(editable: &[&str]) -> Lesson {
        let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
        let mut l = m.lesson("02-file").unwrap().clone();
        l.editable = editable.iter().map(|s| s.to_string()).collect();
        l
    }

    fn list(editable: &[&str], text: &str) -> Removed {
        let sol = tempfile::tempdir().unwrap();
        fs::write(sol.path().join(REMOVED_FILE), text).unwrap();
        removed_list(&lesson(editable), sol.path())
    }

    fn lines(r: &Removed) -> Vec<Option<usize>> {
        r.problems.iter().map(|(l, _)| *l).collect()
    }

    #[test]
    fn link_schemes_are_read_as_a_browser_reads_them() {
        for (dest, want) in [
            ("javascript:alert(1)", Some("javascript")),
            ("JAVASCRIPT:x", Some("javascript")),
            ("java\tscript:x", Some("javascript")),
            ("java\nscript:x", Some("javascript")),
            (" \u{1}javascript:x", Some("javascript")),
            ("data:text/html,x", Some("data")),
            ("vbscript:x", Some("vbscript")),
            ("file:///etc/passwd", Some("file")),
            ("blob:x", Some("blob")),
            ("1nope:x", Some("1nope")),
            ("https://example.com/a:b", None),
            ("HTTP://example.com", None),
            ("mailto:a@example.com", None),
            ("page.md", None),
            ("../a/b.md", None),
            ("./a:b", None),
            ("a/b:c", None),
            ("#frag:x", None),
            ("?q=a:b", None),
            ("//example.com/x", None),
            ("", None),
        ] {
            assert_eq!(refused_link_scheme(dest).as_deref(), want, "{dest:?}");
        }
    }

    #[test]
    fn no_file_is_an_empty_list() {
        let sol = tempfile::tempdir().unwrap();
        let r = removed_list(&lesson(&["a.txt"]), sol.path());
        assert!(r.paths.is_empty() && r.problems.is_empty(), "{r:?}");
    }

    #[test]
    fn files_and_folders_in_the_starter_are_accepted() {
        let r = list(
            &["a.txt", "old/b.txt", "old/c.txt"],
            "# gone\n\na.txt\n./old/\n",
        );
        assert!(r.problems.is_empty(), "{r:?}");
        assert_eq!(r.paths, vec![PathBuf::from("a.txt"), PathBuf::from("old")]);
        assert!(r.covers("old/b.txt") && r.covers("a.txt") && !r.covers("keep.txt"));
    }

    #[test]
    fn a_path_outside_the_working_copy_is_rejected() {
        let r = list(&["a.txt"], "a.txt\n../a.txt\n/etc/hosts\n");
        assert_eq!(lines(&r), vec![Some(2), Some(3)], "{r:?}");
        assert!(
            r.problems[0].1.contains("outside the working folder"),
            "{r:?}"
        );
        assert!(r.problems[1].1.contains("must be a relative path"), "{r:?}");
        assert_eq!(r.paths, vec![PathBuf::from("a.txt")]);
    }

    #[test]
    fn a_path_not_in_the_starter_is_rejected() {
        let r = list(&["a.txt", "old/b.txt"], "b.txt\nold/b\nol\n");
        assert_eq!(lines(&r), vec![Some(1), Some(2), Some(3)], "{r:?}");
        assert!(r.problems[0].1.contains("isn't in the starter"), "{r:?}");
        assert!(r.paths.is_empty());
    }

    #[test]
    fn a_path_the_solution_also_has_is_rejected() {
        let sol = tempfile::tempdir().unwrap();
        fs::create_dir_all(sol.path().join("old")).unwrap();
        fs::write(sol.path().join("old/new.txt"), "n").unwrap();
        fs::write(sol.path().join("a.txt"), "a").unwrap();
        fs::write(sol.path().join(REMOVED_FILE), "a.txt\nold\nb.txt\n").unwrap();
        let r = removed_list(&lesson(&["a.txt", "old/x.txt", "b.txt"]), sol.path());
        assert_eq!(lines(&r), vec![Some(1), Some(2)], "{r:?}");
        assert!(
            r.problems
                .iter()
                .all(|(_, m)| m.contains("also in the solution")),
            "{r:?}"
        );
        assert_eq!(r.paths, vec![PathBuf::from("b.txt")]);
    }

    #[test]
    fn only_the_top_level_list_is_left_out_of_the_copy() {
        let sol = tempfile::tempdir().unwrap();
        fs::create_dir_all(sol.path().join("sub")).unwrap();
        fs::write(sol.path().join(REMOVED_FILE), "a.txt\n").unwrap();
        fs::write(sol.path().join("sub").join(REMOVED_FILE), "x\n").unwrap();
        let work = tempfile::tempdir().unwrap();
        copy_tree(sol.path(), work.path(), true).unwrap();
        assert!(!work.path().join(REMOVED_FILE).exists());
        assert!(work.path().join("sub").join(REMOVED_FILE).is_file());
    }

    #[test]
    fn removed_itself_and_the_whole_copy_are_rejected() {
        let r = list(&[".removed", "a.txt"], ".removed\n./.removed\n.\n");
        assert_eq!(lines(&r), vec![Some(1), Some(2), Some(3)], "{r:?}");
        assert!(r.problems[0].1.contains("can't list itself"), "{r:?}");
        assert!(r.problems[2].1.contains("whole working copy"), "{r:?}");
    }

    #[test]
    fn applying_deletes_files_and_folders_only_inside_work() {
        let base = tempfile::tempdir().unwrap();
        let work = base.path().join("work");
        fs::create_dir_all(work.join("old")).unwrap();
        fs::write(work.join("a.txt"), "a").unwrap();
        fs::write(work.join("old/b.txt"), "b").unwrap();
        fs::write(work.join("keep.txt"), "k").unwrap();
        fs::write(base.path().join("outside.txt"), "o").unwrap();
        let r = Removed {
            paths: vec!["a.txt".into(), "old".into(), "never-there.txt".into()],
            problems: vec![],
        };
        apply_removed(&work, &r).unwrap();
        assert!(!work.join("a.txt").exists() && !work.join("old").exists());
        assert!(work.join("keep.txt").exists() && base.path().join("outside.txt").exists());
    }

    /// Every check and Run goes through `with_context_exec`, so this is where a
    /// lesson-mode Neovim lesson's checks learn to use the sandbox.
    #[test]
    fn with_context_marks_lesson_mode_neovim() {
        let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
        let work = tempfile::tempdir().unwrap();
        for (cfg, want) in [(NvimConfig::Clean, false), (NvimConfig::Lesson, true)] {
            let mut l = lesson(&["notes.txt"]);
            l.work_area = crate::module::WorkArea::Neovim;
            l.nvim_config = cfg;
            let exec = crate::check::exec::default_exec();
            let got =
                with_context_exec(&m, &l, work.path(), None, None, exec, |ctx| ctx.nvim_lesson);
            assert_eq!(got, Ok(want), "{cfg:?}");
        }
    }
}
