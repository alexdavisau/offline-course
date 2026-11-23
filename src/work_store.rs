//! Where a learner's working files and answer drafts live: folders under
//! `{data}/work` in the local app, rows in `progress.db` on the server
//! (design §3.11). The server's store never touches the filesystem beyond
//! reading a lesson's starter files.

use std::collections::HashMap;
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use crate::accounts::files::{conflict_name, FileError, FileStore, PutOutcome, CONFLICT_SUFFIX};
use crate::check::answer::{answers_file, parse_answers_file, ANSWERS_FILE};
use crate::check::files::{safe_join, safe_join_existing};
use crate::module::{Lesson, Module, WorkArea};
use crate::workspace::{Workspace, WorkspaceError};

/// The single-answer lesson's draft.
pub const ANSWER_FILE: &str = "answer.txt";

/// A story lesson's path (Adventure_Design §3.3): one scene id per line.
/// Only the story route writes it, after replaying it; it syncs like
/// `answer.txt`, so whatever reads it replays it again.
pub const STORY_PATH_FILE: &str = "story_path.txt";

#[derive(Debug)]
pub enum WorkError {
    /// The lesson has no such file for the learner to open or save.
    NotEditable(String),
    /// Nothing stored under that name (a `.conflict` already dismissed).
    NotFound(String),
    /// Over a size limit; the message is for the person.
    TooLarge(String),
    /// The saved answers can't be read; the message is for the person.
    BadAnswers(String),
    /// The device's `edited_at` is outside the allowed window.
    BadClock,
    /// A page save would replace another device's waiting copy of the
    /// file (named here); use it or dismiss it first.
    UnresolvedConflict(String),
    /// A dismiss of a `.conflict` copy (named here) that changed since the
    /// page was shown it: nothing was deleted.
    CopyChanged(String),
    Io(io::Error),
    Db(FileError),
}

impl fmt::Display for WorkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkError::NotEditable(n) => write!(f, "{n} is not editable in this lesson"),
            WorkError::NotFound(n) => write!(f, "there is no {n}"),
            WorkError::TooLarge(msg) | WorkError::BadAnswers(msg) => write!(f, "{msg}"),
            WorkError::BadClock => write!(f, "{}", crate::accounts::files::BAD_CLOCK),
            WorkError::UnresolvedConflict(n) => write!(
                f,
                "{n} has another device's copy waiting: use it or dismiss it first"
            ),
            WorkError::CopyChanged(n) => write!(f, "{n} changed since it was shown: choose again"),
            WorkError::Io(e) => write!(f, "{e}"),
            WorkError::Db(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for WorkError {}

impl From<io::Error> for WorkError {
    fn from(e: io::Error) -> Self {
        WorkError::Io(e)
    }
}

impl From<WorkspaceError> for WorkError {
    fn from(e: WorkspaceError) -> Self {
        match e {
            WorkspaceError::NotEditable(n) => WorkError::NotEditable(n),
            WorkspaceError::Io(e) => WorkError::Io(e),
        }
    }
}

impl From<FileError> for WorkError {
    fn from(e: FileError) -> Self {
        match e {
            FileError::TooLarge(msg) => WorkError::TooLarge(msg),
            FileError::BadClock => WorkError::BadClock,
            FileError::ConflictName(n) => WorkError::NotEditable(n),
            FileError::UnresolvedConflict(n) => WorkError::UnresolvedConflict(n),
            FileError::CopyChanged(n) => WorkError::CopyChanged(n),
            e => WorkError::Db(e),
        }
    }
}

/// What a Check brought to save, from a page that read it at `base_seq`.
#[derive(Debug, Clone)]
pub struct Draft {
    pub base_seq: Option<i64>,
    pub content: DraftContent,
}

#[derive(Debug, Clone)]
pub enum DraftContent {
    Answer(String),
    Answers(Vec<String>),
}

/// What a check reads: the folder it runs in and the learner's answers.
pub struct CheckInputs {
    pub dir: PathBuf,
    pub answer: Option<String>,
    /// `None` lets an `answers` check read the working copy's file (local).
    pub answers: Option<Vec<String>>,
    /// The draft the request brought, saved by [`WorkStore::save_draft`]:
    /// in practice before the check runs, in an event once the check may
    /// be recorded for the table. `None` when nothing was sent.
    pub draft: Option<Draft>,
    /// On the server, for a lesson whose check runs code: the learner's
    /// files, as the sandbox's `/work` gets them. `None` in the local app,
    /// whose checks read `dir`, and for answer lessons.
    pub work_files: Option<Vec<(String, Vec<u8>)>>,
}

impl CheckInputs {
    /// Whether the check had nothing to check (P20): every answer box
    /// empty, or every editable file still its starter. Blank attempts
    /// never count as an event's wrong answers. A local `answers` check
    /// reads its own file, so it reports `false`.
    pub fn is_blank(&self, l: &Lesson) -> bool {
        if l.check.stores_answers() {
            return self
                .answers
                .as_ref()
                .is_some_and(|a| a.iter().all(|x| x.trim().is_empty()));
        }
        if l.work_area.keeps_answer() {
            return self.answer.as_deref().is_none_or(|a| a.trim().is_empty());
        }
        l.editable.iter().all(|name| {
            let mine = match &self.work_files {
                Some(files) => files
                    .iter()
                    .find(|(n, _)| n == name)
                    .map(|(_, b)| b.clone()),
                None => safe_join(&self.dir, name)
                    .ok()
                    .and_then(|p| std::fs::read(p).ok()),
            };
            starter_bytes(l, name).ok().flatten() == mine
        })
    }
}

/// What a save did, for the page: the `seq` the name now holds (`None`
/// on disk) and, after a conflict, where the other version was kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saved {
    pub seq: Option<i64>,
    pub conflict: Option<String>,
}

impl From<PutOutcome> for Saved {
    fn from(o: PutOutcome) -> Self {
        let seq = Some(o.seq());
        match o {
            PutOutcome::Conflict { loser_name, .. } => Saved {
                seq,
                conflict: Some(loser_name),
            },
            _ => Saved {
                seq,
                conflict: None,
            },
        }
    }
}

/// The lesson's own names the server stores for a learner: its editable
/// files, plus `answer.txt` (answer and story lessons) or `answers.toml`
/// (answers and choice lessons), and a story lesson's `story_path.txt`.
pub fn stored_names(l: &Lesson) -> Vec<&str> {
    let mut names: Vec<&str> = l.editable.iter().map(String::as_str).collect();
    if l.check.stores_answers() {
        names.push(ANSWERS_FILE);
    } else if l.work_area.keeps_answer() {
        names.push(ANSWER_FILE);
    }
    if l.work_area == WorkArea::Story {
        names.push(STORY_PATH_FILE);
    }
    names
}

/// Whether the server may hold `name` for this lesson: one of
/// [`stored_names`] or its `.conflict` twin. Only the store writes a twin
/// (`FileStore::put` refuses one); the file routes may read and dismiss it.
pub fn may_store(l: &Lesson, name: &str) -> bool {
    let base = name.strip_suffix(CONFLICT_SUFFIX).unwrap_or(name);
    stored_names(l).contains(&base)
}

fn is_conflict(name: &str) -> bool {
    name.ends_with(CONFLICT_SUFFIX)
}

/// A lesson file as it starts: the lesson folder's copy, or `None`.
fn starter(l: &Lesson, name: &str) -> Result<Option<String>, WorkError> {
    let path = safe_join(&l.dir, name).map_err(|_| WorkError::NotEditable(name.to_string()))?;
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// A lesson file's starter bytes, or `None` when it has no starter.
fn starter_bytes(l: &Lesson, name: &str) -> Result<Option<Vec<u8>>, WorkError> {
    let path = safe_join(&l.dir, name).map_err(|_| WorkError::NotEditable(name.to_string()))?;
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// A `.conflict` copy as a page was shown it, for a conditional dismiss:
/// its `seq` (the server) and the digest of its content ([`copy_digest`],
/// the identity on disk, where there is no `seq`). Neither: unconditional.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    pub seq: Option<i64>,
    pub digest: Option<String>,
}

/// The identity of a copy's content: SHA-256, lowercase hex.
pub fn copy_digest(content: &str) -> String {
    crate::accounts::token::digest(content)
}

/// A learner's working files: on disk (local) or in the database (server).
#[derive(Clone)]
pub enum WorkStore {
    Disk(Arc<Workspace>),
    Db(Arc<FileStore>),
}

impl WorkStore {
    /// A lesson file through the file routes (never `answers.toml`), with
    /// the `seq` it is stored at (`None` on disk, or for a starter). A file
    /// not saved yet reads as its starter, or empty; one the learner deleted
    /// reads as empty, never as its starter.
    pub fn read(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
    ) -> Result<(String, Option<i64>), WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                // A permitted file with no starter does not exist yet.
                match ws.read(learner, m, l, name) {
                    // A dismissed (or never made) `.conflict` copy is gone.
                    Err(WorkspaceError::Io(e))
                        if e.kind() == io::ErrorKind::NotFound && is_conflict(name) =>
                    {
                        Err(WorkError::NotFound(name.to_string()))
                    }
                    Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
                        Ok((String::new(), None))
                    }
                    r => Ok((r?, None)),
                }
            }
            WorkStore::Db(files) => {
                file_route_name(l, name)?;
                if let Some(f) = files.get(learner, &m.id, &l.key, revision(l), name)? {
                    return Ok((f.content, Some(f.seq)));
                }
                if is_conflict(name) {
                    return Err(WorkError::NotFound(name.to_string()));
                }
                // A file the learner deleted doesn't exist, as checks and
                // Run see it (`work_files`): empty, as a working copy's
                // missing file reads, never its starter.
                if files.is_deleted(learner, &m.id, &l.key, revision(l), name)? {
                    return Ok((String::new(), None));
                }
                Ok((starter(l, name)?.unwrap_or_default(), None))
            }
        }
    }

    /// Saves a lesson file through the file routes (never `answers.toml`
    /// or a `.conflict`). `base_seq` is the `seq` the page read; a stale
    /// one keeps both versions (§3.11).
    pub fn write(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
        content: &str,
        base_seq: Option<i64>,
    ) -> Result<Saved, WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                ws.write(learner, m, l, name, content)?;
                Ok(Saved::default())
            }
            WorkStore::Db(files) => {
                file_route_name(l, name)?;
                let out =
                    files.save(learner, &m.id, &l.key, revision(l), name, content, base_seq)?;
                Ok(out.into())
            }
        }
    }

    /// The saved boxes' file text and its `seq`; `None` before the first save.
    pub fn read_answers(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<(Option<String>, Option<i64>), WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                match ws.read_answers(learner, m, l) {
                    Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => {
                        Ok((None, None))
                    }
                    r => Ok((Some(r?), None)),
                }
            }
            WorkStore::Db(files) => {
                answers_only(l)?;
                let f = files.get(learner, &m.id, &l.key, revision(l), ANSWERS_FILE)?;
                Ok(match f {
                    Some(f) => (Some(f.content), Some(f.seq)),
                    None => (None, None),
                })
            }
        }
    }

    /// Saves the boxes, in item order, as `answers.toml`, from a page that
    /// read them at `base_seq`.
    pub fn write_answers(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        answers: &[String],
        base_seq: Option<i64>,
    ) -> Result<Saved, WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                ws.write_answers(learner, m, l, answers)?;
                Ok(Saved::default())
            }
            WorkStore::Db(files) => {
                answers_only(l)?;
                let text = answers_file(answers);
                let out = files.save(
                    learner,
                    &m.id,
                    &l.key,
                    revision(l),
                    ANSWERS_FILE,
                    &text,
                    base_seq,
                )?;
                Ok(out.into())
            }
        }
    }

    /// Discards the learner's edits. On the server, in one transaction:
    /// each saved file goes back to its starter (a write, so other devices
    /// hear of it); conflict copies and older revisions become tombstones.
    pub fn reset(&self, learner: &str, m: &Module, l: &Lesson) -> Result<(), WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.reset(learner, m, l)?;
                Ok(())
            }
            WorkStore::Db(files) => {
                let mut starters = HashMap::new();
                let mut restore = Vec::new();
                for name in stored_names(l) {
                    let start = if name == ANSWERS_FILE {
                        answers_file(&[])
                    } else {
                        match starter(l, name)? {
                            Some(text) => {
                                restore.push(name);
                                text
                            }
                            None => String::new(),
                        }
                    };
                    starters.insert(name.to_string(), start);
                }
                files.reset(learner, &m.id, &l.key, revision(l), &starters, &restore)?;
                Ok(())
            }
        }
    }

    /// The files that have a `.conflict` copy waiting, by their own name.
    /// Never creates a working copy.
    pub fn conflicts(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<Vec<String>, WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                let dir = match ws.dir(learner, m, l) {
                    Ok(d) if d.is_dir() => d,
                    _ => return Ok(vec![]),
                };
                Ok(stored_names(l)
                    .into_iter()
                    .filter(|e| {
                        safe_join_existing(&dir, &conflict_name(e)).is_ok_and(|p| p.is_file())
                    })
                    .map(str::to_string)
                    .collect())
            }
            WorkStore::Db(files) => Ok(files
                .list(learner, &m.id, &l.key, revision(l))?
                .into_iter()
                .filter_map(|f| f.name.strip_suffix(CONFLICT_SUFFIX).map(str::to_string))
                .collect()),
        }
    }

    /// Dismisses a `.conflict` copy; any other name is refused. On the
    /// server it leaves a tombstone, so other devices drop theirs. With
    /// `seen` (the copy as the page read it), a copy that changed since is
    /// kept ([`WorkError::CopyChanged`]): on the server by its `seq`, on
    /// disk (no `seq`) by the digest of its content (Plan 2f N8, N13).
    pub fn dismiss(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        name: &str,
        seen: &Seen,
    ) -> Result<(), WorkError> {
        if !is_conflict(name) {
            return Err(WorkError::NotEditable(name.to_string()));
        }
        match self {
            WorkStore::Disk(ws) => {
                if !may_store(l, name) {
                    return Err(WorkError::NotEditable(name.to_string()));
                }
                let dir = ws.dir(learner, m, l)?;
                let path = safe_join_existing(&dir, name)
                    .map_err(|_| WorkError::NotEditable(name.to_string()))?;
                // A sync pull may have written a newer copy over the one
                // shown: compare before removing. (The pull's write could
                // still land between the two, a window of microseconds in
                // this process; accepted.)
                if let Some(want) = &seen.digest {
                    match std::fs::read_to_string(&path) {
                        Ok(now) if copy_digest(&now) != *want => {
                            return Err(WorkError::CopyChanged(name.to_string()))
                        }
                        Ok(_) => {}
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {
                            return Err(WorkError::NotFound(name.to_string()))
                        }
                        Err(e) => return Err(e.into()),
                    }
                }
                match std::fs::remove_file(path) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => {
                        Err(WorkError::NotFound(name.to_string()))
                    }
                    r => Ok(r?),
                }
            }
            WorkStore::Db(files) => {
                file_route_name(l, name)?;
                if files.dismiss(learner, &m.id, &l.key, revision(l), name, seen.seq)? {
                    Ok(())
                } else {
                    Err(WorkError::NotFound(name.to_string()))
                }
            }
        }
    }

    /// The learner's editable files for a run that gets them as bytes (the
    /// server's sandbox): each as saved, else its starter. The starter
    /// stands in only for a file the learner never touched: one they
    /// deleted is left out, as is a file with neither, so it doesn't exist
    /// yet, as in a working copy. On disk the working copy is read, never
    /// through a link.
    pub fn work_files(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<Vec<(String, Vec<u8>)>, WorkError> {
        let mut out = Vec::new();
        match self {
            WorkStore::Disk(ws) => {
                let dir = ws.ensure(learner, m, l)?;
                for name in &l.editable {
                    let path = safe_join_existing(&dir, name)
                        .map_err(|_| WorkError::NotEditable(name.clone()))?;
                    match std::fs::read(path) {
                        Ok(bytes) => out.push((name.clone(), bytes)),
                        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                        Err(e) => return Err(e.into()),
                    }
                }
            }
            WorkStore::Db(files) => {
                for name in &l.editable {
                    let (id, key, rev) = (&m.id, &l.key, revision(l));
                    let bytes = match files.get(learner, id, key, rev, name)? {
                        Some(f) => Some(f.content.into_bytes()),
                        None if files.is_deleted(learner, id, key, rev, name)? => None,
                        None => starter_bytes(l, name)?,
                    };
                    if let Some(bytes) = bytes {
                        out.push((name.clone(), bytes));
                    }
                }
            }
        }
        Ok(out)
    }

    /// What the check reads, with what the Check brought as its `draft`
    /// (saved by [`WorkStore::save_draft`]: in practice before the check
    /// runs, so a busy or failed run keeps it; in an event only once the
    /// check may be recorded, so a refused one changes nothing). Without a body the saved draft is
    /// checked. On the
    /// server the lesson folder stands in as the work dir, and nothing is
    /// read from it: answer checks read the answers, and a check that runs
    /// code gets the learner's files as `work_files`, for the sandbox.
    pub fn check_inputs(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        answer: Option<String>,
        answers: Option<Vec<String>>,
        base_seq: Option<i64>,
    ) -> Result<CheckInputs, WorkError> {
        let dir = match self {
            WorkStore::Disk(ws) => ws.ensure(learner, m, l)?,
            WorkStore::Db(_) => l.dir.clone(),
        };
        if matches!(self, WorkStore::Db(_)) && !l.work_area.keeps_answer() {
            // The page saves the files through the file routes before a
            // Check, so nothing comes with it; the stored files are checked.
            return Ok(CheckInputs {
                dir,
                answer: None,
                answers: Some(Vec::new()),
                draft: None,
                work_files: Some(self.work_files(learner, m, l)?),
            });
        }
        if l.check.stores_answers() {
            let draft = answers.clone().map(|a| Draft {
                base_seq,
                content: DraftContent::Answers(a),
            });
            let answers = match (self, answers) {
                (_, Some(a)) => Some(a),
                // The local check reads `answers.toml` itself.
                (WorkStore::Disk(_), None) => None,
                (WorkStore::Db(_), None) => Some(match self.read_answers(learner, m, l)?.0 {
                    Some(text) => parse_answers_file(&text)
                        .map_err(|e| WorkError::BadAnswers(e.to_string()))?,
                    None => vec![],
                }),
            };
            return Ok(CheckInputs {
                dir,
                answer: None,
                answers,
                draft,
                work_files: None,
            });
        }
        let (answer, draft) = match answer {
            Some(a) => {
                let draft = Draft {
                    base_seq,
                    content: DraftContent::Answer(a.clone()),
                };
                (Some(a), Some(draft))
            }
            None => (self.saved_answer(learner, m, l)?, None),
        };
        // An answer check never reads `answers`; on the server it is given
        // empty so nothing could look for a file.
        let answers = matches!(self, WorkStore::Db(_)).then(Vec::new);
        Ok(CheckInputs {
            dir,
            answer,
            answers,
            draft,
            work_files: None,
        })
    }

    /// Saves a Check's draft (so a reload shows what was checked).
    pub fn save_draft(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        draft: &Draft,
    ) -> Result<Saved, WorkError> {
        match &draft.content {
            DraftContent::Answers(a) => self.write_answers(learner, m, l, a, draft.base_seq),
            DraftContent::Answer(a) => self.save_answer(learner, m, l, a, draft.base_seq),
        }
    }

    /// Saves boxes made at `edited_at` (Unix seconds) on `device_id`,
    /// such as an answer a phone checked offline (PWA design section 3.6):
    /// only when no saved draft changed after them, so a later edit made
    /// here is never replaced by an older one. `true` when they were
    /// saved. A time the store won't take (over 400 days old) is saved at
    /// the server's time, when there is no newer draft.
    pub fn save_draft_made_at(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        draft: &DraftContent,
        edited_at: i64,
        device_id: &str,
    ) -> Result<bool, WorkError> {
        let files = match self {
            WorkStore::Disk(_) => {
                // Disk keeps no edit times: the boxes are saved.
                let d = Draft {
                    base_seq: None,
                    content: draft.clone(),
                };
                self.save_draft(learner, m, l, &d)?;
                return Ok(true);
            }
            WorkStore::Db(files) => files,
        };
        let (name, text) = match draft {
            DraftContent::Answers(a) => {
                answers_only(l)?;
                (ANSWERS_FILE, answers_file(a))
            }
            DraftContent::Answer(a) => {
                file_route_name(l, ANSWER_FILE)?;
                (ANSWER_FILE, a.clone())
            }
        };
        let stored = files.get(learner, &m.id, &l.key, revision(l), name)?;
        if stored.as_ref().is_some_and(|f| f.edited_at > edited_at) {
            return Ok(false);
        }
        let base_seq = stored.map(|f| f.seq);
        let put = files.put(
            learner,
            &m.id,
            &l.key,
            revision(l),
            name,
            &text,
            edited_at,
            device_id,
            base_seq,
        );
        match put {
            Err(FileError::BadClock) => {
                files.save(learner, &m.id, &l.key, revision(l), name, &text, base_seq)?;
            }
            r => {
                r?;
            }
        }
        Ok(true)
    }

    fn save_answer(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        answer: &str,
        base_seq: Option<i64>,
    ) -> Result<Saved, WorkError> {
        match self {
            WorkStore::Disk(ws) => {
                ws.write(learner, m, l, ANSWER_FILE, answer)?;
                Ok(Saved::default())
            }
            WorkStore::Db(_) => self.write(learner, m, l, ANSWER_FILE, answer, base_seq),
        }
    }

    /// `answer.txt` as saved, else its starter; `None` when neither exists.
    fn saved_answer(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<Option<String>, WorkError> {
        match self {
            WorkStore::Disk(ws) => match ws.read(learner, m, l, ANSWER_FILE) {
                Ok(a) => Ok(Some(a)),
                Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            },
            WorkStore::Db(files) => {
                file_route_name(l, ANSWER_FILE)?;
                match files.get(learner, &m.id, &l.key, revision(l), ANSWER_FILE)? {
                    Some(f) => Ok(Some(f.content)),
                    None => starter(l, ANSWER_FILE),
                }
            }
        }
    }

    /// A story lesson's saved path, unreplayed, and the `seq` it is stored
    /// at (`None` on disk, or before the first save). Empty before then,
    /// and when the working copy's file can't be read (not UTF-8, or not a
    /// file): whatever reads it replays it, so empty only means `start`.
    pub fn read_story_path(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
    ) -> Result<(Vec<String>, Option<i64>), WorkError> {
        story_only(l)?;
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                match ws.read_story_path(learner, m, l) {
                    Ok(text) => Ok((parse_story_path(&text), None)),
                    Err(WorkspaceError::Io(_)) => Ok((vec![], None)),
                    Err(e) => Err(e.into()),
                }
            }
            WorkStore::Db(files) => {
                let f = files.get(learner, &m.id, &l.key, revision(l), STORY_PATH_FILE)?;
                Ok(match f {
                    Some(f) => (parse_story_path(&f.content), Some(f.seq)),
                    None => (vec![], None),
                })
            }
        }
    }

    /// Saves a replayed story path, from a read at `base_seq`, and gives
    /// the path now stored, and whether it is this save's. When another
    /// writer got there first (a sync, a second tab), its path is kept and
    /// returned, unreplayed, so the caller answers from what a later check
    /// will read.
    pub fn save_story_path(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        path: &[String],
        base_seq: Option<i64>,
    ) -> Result<(Vec<String>, bool), WorkError> {
        match self.write_story_path(learner, m, l, path, base_seq) {
            Ok(Saved { conflict: None, .. }) => Ok((path.to_vec(), true)),
            Ok(_) | Err(WorkError::UnresolvedConflict(_)) => {
                Ok((self.read_story_path(learner, m, l)?.0, false))
            }
            Err(e) => Err(e),
        }
    }

    /// Saves a replayed story path, from a read at `base_seq`.
    pub fn write_story_path(
        &self,
        learner: &str,
        m: &Module,
        l: &Lesson,
        path: &[String],
        base_seq: Option<i64>,
    ) -> Result<Saved, WorkError> {
        story_only(l)?;
        let text = story_path_file(path);
        match self {
            WorkStore::Disk(ws) => {
                ws.ensure(learner, m, l)?;
                ws.write_story_path(learner, m, l, &text)?;
                Ok(Saved::default())
            }
            WorkStore::Db(files) => {
                let out = files.save(
                    learner,
                    &m.id,
                    &l.key,
                    revision(l),
                    STORY_PATH_FILE,
                    &text,
                    base_seq,
                )?;
                Ok(out.into())
            }
        }
    }
}

/// A saved story path's scene ids, one per line; blank lines are skipped.
fn parse_story_path(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// A story path as `story_path.txt` holds it.
fn story_path_file(path: &[String]) -> String {
    path.iter().map(|id| format!("{id}\n")).collect()
}

fn story_only(l: &Lesson) -> Result<(), WorkError> {
    if l.work_area == WorkArea::Story {
        Ok(())
    } else {
        Err(WorkError::NotEditable(STORY_PATH_FILE.to_string()))
    }
}

fn revision(l: &Lesson) -> i64 {
    i64::from(l.revision)
}

/// A name the file routes may use on the server: storable, and never
/// `answers.toml` or `story_path.txt`, which only the answers and story
/// routes write.
fn file_route_name(l: &Lesson, name: &str) -> Result<(), WorkError> {
    if name == ANSWERS_FILE || name == STORY_PATH_FILE || !may_store(l, name) {
        return Err(WorkError::NotEditable(name.to_string()));
    }
    Ok(())
}

fn answers_only(l: &Lesson) -> Result<(), WorkError> {
    if l.check.stores_answers() {
        Ok(())
    } else {
        Err(WorkError::NotEditable(ANSWERS_FILE.to_string()))
    }
}
