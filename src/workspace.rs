use crate::accounts::files::CONFLICT_SUFFIX;
use crate::check::answer::ANSWERS_FILE;
use crate::check::files::safe_join_existing;
use crate::check::CheckSpec;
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
}

impl Workspace {
    pub fn new(data_dir: &Path) -> Self {
        Workspace {
            data_dir: data_dir.to_path_buf(),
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
    pub fn ensure(&self, learner_id: &str, m: &Module, l: &Lesson) -> io::Result<PathBuf> {
        let dir = self.dir(learner_id, m, l)?;
        if !dir.exists() {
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

    /// Discards the learner's edits and restores the starter files.
    pub fn reset(&self, learner_id: &str, m: &Module, l: &Lesson) -> io::Result<PathBuf> {
        let dir = self.dir(learner_id, m, l)?;
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        self.ensure(learner_id, m, l)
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

    /// `answers.toml` in the working copy of an `answers` lesson; any other
    /// lesson has none.
    fn answers_target(
        &self,
        learner_id: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<PathBuf, WorkspaceError> {
        if !matches!(l.check, CheckSpec::Answers { .. }) {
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
