use crate::accounts::files::CONFLICT_SUFFIX;
use crate::check::answer::ANSWERS_FILE;
use crate::check::files::safe_join_existing;
use crate::module::{Lesson, Module};
use crate::validate::copy_starter;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum WorkspaceError {
    NotEditable(String),
    Io(io::Error),
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkspaceError::NotEditable(n) => write!(f, "{n} is not editable in this lesson"),
            WorkspaceError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for WorkspaceError {}

impl From<io::Error> for WorkspaceError {
    fn from(e: io::Error) -> Self {
        WorkspaceError::Io(e)
    }
}

/// Per-learner working copies of lesson files under `{data}/work/`.
pub struct Workspace {
    data_dir: PathBuf,
    /// One lock per working copy, held while it is made, set up or reset,
    /// so two tabs (or a Reset during a setup) never wipe a copy another
    /// is setting up or using.
    locks:
        std::sync::Mutex<std::collections::HashMap<PathBuf, std::sync::Arc<std::sync::Mutex<()>>>>,
}

impl Workspace {
    pub fn new(data_dir: &Path) -> Self {
        Workspace {
            data_dir: data_dir.to_path_buf(),
            locks: Default::default(),
        }
    }

    pub fn dir(&self, learner_id: &str, m: &Module, l: &Lesson) -> io::Result<PathBuf> {
        for part in [learner_id, m.id.as_str(), l.key.as_str()] {
            let mut comps = Path::new(part).components();
            let single = matches!(
                (comps.next(), comps.next()),
                (Some(std::path::Component::Normal(_)), None)
            );
            if !single || part.contains(['/', '\\']) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("invalid path component {part:?}"),
                ));
            }
        }
        // Nothing from `work/` down may be a symlink, or a working copy could
        // be pointed at (and written through to) a folder outside it.
        let rel = format!("work/{learner_id}/{}/{}", m.id, l.key);
        safe_join_existing(&self.data_dir, &rel).map_err(io::Error::other)
    }

    /// Creates the working folder with starter files if it does not exist yet.
    /// A lesson with `[setup]` gets its pending marker first
    /// ([`pending_marker`]): `ensure` never runs the setup itself, since it
    /// is also called by sync and by file reads, which must run no module
    /// code. [`prepare`](Self::prepare) runs it.
    pub fn ensure(&self, learner_id: &str, m: &Module, l: &Lesson) -> io::Result<PathBuf> {
        let dir = self.dir(learner_id, m, l)?;
        if dir.exists() {
            return Ok(dir);
        }
        let lock = self.lock_for(&dir);
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        self.ensure_locked(&dir, l)
    }

    /// The working copy's lock ([`Workspace::locks`]).
    fn lock_for(&self, dir: &Path) -> std::sync::Arc<std::sync::Mutex<()>> {
        let mut locks = self.locks.lock().unwrap_or_else(|e| e.into_inner());
        locks.entry(dir.to_path_buf()).or_default().clone()
    }

    /// [`ensure`](Self::ensure)'s work, with the copy's lock held.
    fn ensure_locked(&self, dir: &Path, l: &Lesson) -> io::Result<PathBuf> {
        let dir = dir.to_path_buf();
        if !dir.exists() {
            if l.setup.is_some() {
                if let Some(parent) = dir.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(pending_marker(&dir), b"")?;
            }
            fs::create_dir_all(&dir)?;
            // A refused or half-made copy is removed, so the next try
            // doesn't find a working copy without its starters.
            if let Err(e) = copy_starter(l, &dir) {
                let _ = fs::remove_dir_all(&dir);
                return Err(e);
            }
        }
        Ok(dir)
    }

    /// The working copy, ready for the learner: [`ensure`](Self::ensure)d,
    /// then, if the lesson's setup hasn't run in it, set up. Setup always
    /// runs on a fresh copy of the starters: a copy whose marker is still
    /// there (made by `ensure`, or left by an app that quit mid-setup) is
    /// removed and made again first. On success the marker goes; on
    /// failure the copy goes too, so nothing half set up is ever opened or
    /// checked, and the next call tries again. Only routes that may run the
    /// module's code (after its trust check) call this.
    pub fn prepare(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<PathBuf, PrepareError> {
        let dir = self.dir(learner_id, m, l)?;
        let lock = self.lock_for(&dir);
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        let dir = self.ensure_locked(&dir, l)?;
        let marker = pending_marker(&dir);
        if l.setup.is_none() || !marker.exists() {
            return Ok(dir);
        }
        fs::remove_dir_all(&dir)?;
        fs::create_dir_all(&dir)?;
        let ran = copy_starter(l, &dir)
            .map_err(PrepareError::Io)
            .and_then(|()| crate::setup::run_setup(m, l, &dir).map_err(PrepareError::Setup));
        match ran {
            Ok(()) => {
                fs::remove_file(&marker)?;
                Ok(dir)
            }
            Err(e) => {
                // The marker stays with no copy; `ensure` makes both again.
                let _ = fs::remove_dir_all(&dir);
                Err(e)
            }
        }
    }

    /// Discards the learner's edits and restores the starter files. A
    /// lesson with setup is left pending: its terminal runs the setup again
    /// when it next opens ([`prepare`](Self::prepare)).
    pub fn reset(&self, learner_id: &str, m: &Module, l: &Lesson) -> io::Result<PathBuf> {
        let dir = self.dir(learner_id, m, l)?;
        let lock = self.lock_for(&dir);
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        self.ensure_locked(&dir, l)
    }

    fn target(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
    ) -> Result<PathBuf, WorkspaceError> {
        // `answers.toml` is written only through `write_answers`, which the
        // answers endpoint and Check use; never as a plain lesson file.
        if name == ANSWERS_FILE {
            return Err(WorkspaceError::NotEditable(name.to_string()));
        }
        // Another device's version of a stored file (an editable file,
        // `answer.txt` or `answers.toml`), kept by sync, can be read and
        // dismissed; it is written only through `synced_path`.
        let allowed = if name.ends_with(CONFLICT_SUFFIX) {
            crate::work_store::may_store(l, name)
        } else {
            name == "answer.txt" || l.editable.iter().any(|e| e == name)
        };
        if !allowed {
            return Err(WorkspaceError::NotEditable(name.to_string()));
        }
        safe_join_existing(&self.dir(learner_id, m, l)?, name)
            .map_err(|_| WorkspaceError::NotEditable(name.to_string()))
    }

    pub fn read(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
    ) -> Result<String, WorkspaceError> {
        Ok(fs::read_to_string(self.target(learner_id, m, l, name)?)?)
    }

    pub fn write(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
        content: &str,
    ) -> Result<(), WorkspaceError> {
        // Only sync writes a `.conflict` copy.
        if name.ends_with(CONFLICT_SUFFIX) {
            return Err(WorkspaceError::NotEditable(name.to_string()));
        }
        let path = self.target(learner_id, m, l, name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, content)?;
        Ok(())
    }

    /// Where sync keeps `name` in the working copy: one of the lesson's own
    /// stored names (its editable files, `answer.txt` or `answers.toml`) or
    /// that name's `.conflict` copy. The checked join starts at the lesson's
    /// own folder (itself checked by [`dir`](Self::dir)), so neither the
    /// file nor anything above it may be a symlink.
    pub fn synced_path(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
    ) -> Result<PathBuf, WorkspaceError> {
        if !crate::work_store::may_store(l, name) {
            return Err(WorkspaceError::NotEditable(name.to_string()));
        }
        safe_join_existing(&self.dir(learner_id, m, l)?, name)
            .map_err(|_| WorkspaceError::NotEditable(name.to_string()))
    }

    /// `answers.toml` in the working copy of an `answers` or `choice`
    /// lesson; any other lesson has none.
    fn answers_target(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<PathBuf, WorkspaceError> {
        if !l.check.stores_answers() {
            return Err(WorkspaceError::NotEditable(ANSWERS_FILE.to_string()));
        }
        safe_join_existing(&self.dir(learner_id, m, l)?, ANSWERS_FILE)
            .map_err(|_| WorkspaceError::NotEditable(ANSWERS_FILE.to_string()))
    }

    /// `story_path.txt` in the working copy of a story lesson; any other
    /// lesson has none. Never a file route's name ([`target`](Self::target)):
    /// only the story route writes it.
    fn story_path_target(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<PathBuf, WorkspaceError> {
        let name = crate::work_store::STORY_PATH_FILE;
        if l.work_area != crate::module::WorkArea::Story {
            return Err(WorkspaceError::NotEditable(name.to_string()));
        }
        safe_join_existing(&self.dir(learner_id, m, l)?, name)
            .map_err(|_| WorkspaceError::NotEditable(name.to_string()))
    }

    /// The saved story path's text; `NotFound` before the first save.
    pub fn read_story_path(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<String, WorkspaceError> {
        Ok(fs::read_to_string(
            self.story_path_target(learner_id, m, l)?,
        )?)
    }

    /// Saves the story path's text.
    pub fn write_story_path(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        text: &str,
    ) -> Result<(), WorkspaceError> {
        let path = self.story_path_target(learner_id, m, l)?;
        // The name is the story route's own: a folder there (never a link,
        // `story_path_target` checked) would otherwise block every save.
        // It is the learner's, so it is moved aside, never deleted.
        if path.is_dir() {
            fs::rename(&path, free_name(&path, "moved"))?;
        }
        fs::write(path, text)?;
        Ok(())
    }

    /// The saved boxes' file text; `NotFound` before the first save.
    pub fn read_answers(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<String, WorkspaceError> {
        Ok(fs::read_to_string(self.answers_target(learner_id, m, l)?)?)
    }

    /// Saves the boxes, in item order, as `answers.toml`.
    pub fn write_answers(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
        answers: &[String],
    ) -> Result<(), WorkspaceError> {
        let path = self.answers_target(learner_id, m, l)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, crate::check::answer::answers_file(answers))?;
        Ok(())
    }
}

/// Why [`Workspace::prepare`] couldn't make the working copy ready.
#[derive(Debug)]
pub enum PrepareError {
    Io(io::Error),
    /// The lesson's setup failed; the reason, in plain words.
    Setup(String),
}

impl fmt::Display for PrepareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PrepareError::Io(e) => write!(f, "{e}"),
            PrepareError::Setup(why) => write!(f, "This lesson's setup didn't work: {why}"),
        }
    }
}

impl std::error::Error for PrepareError {}

impl From<io::Error> for PrepareError {
    fn from(e: io::Error) -> Self {
        PrepareError::Io(e)
    }
}

/// The marker beside a working copy whose lesson setup hasn't run yet:
/// `<key>.setup-pending` in the module's folder of the learner's work. A
/// lesson key never holds a `.`, so it can't be another lesson's copy, and
/// it sits outside the copy, so `ls -a` and `git status` never see it.
pub fn pending_marker(dir: &Path) -> PathBuf {
    let mut name = dir.file_name().unwrap_or_default().to_os_string();
    name.push(".setup-pending");
    dir.with_file_name(name)
}

/// `path` with `.<tag>` added, or `.<tag>-N` for the first N not taken.
fn free_name(path: &Path, tag: &str) -> PathBuf {
    let with = |suffix: String| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    std::iter::once(format!(".{tag}"))
        .chain((1..).map(|n| format!(".{tag}-{n}")))
        .map(with)
        .find(|p| fs::symlink_metadata(p).is_err())
        .expect("a free name")
}
