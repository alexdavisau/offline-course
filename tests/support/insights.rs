//! The Insights fixture (Plan 2g, Tasks 1–3, 6 and 7): users, events,
//! opens, event tables and assignments over the `demo` course, written in
//! memory and folded by `trainer::insights::facts` at a fixed [`NOW`].
//!
//! `demo` is a real course package, built here the way `zips.rs` builds
//! courses ([`demo_files`], [`demo_zip`]): one chapter, lessons `L1`, `L2`
//! and `L3`, each at revision 1 until [`Fx::revise`] raises one. `L3` is an
//! `answers` lesson with two goals ("First" and "Second"), so the verified
//! goal labels have something to show. A later task can import the same
//! files into a real server.
//!
//! A test crate that uses this file declares `zips` first:
//!
//! ```ignore
//! #[path = "support/zips.rs"]
//! mod zips;
//! #[path = "support/insights.rs"]
//! mod insights;
//! ```
//!
//! **Who** an event is for (`who`): a username made with [`Fx::user`]
//! (the event goes under that user's id), or any other string, used as
//! the learner id as it is (a local profile's id, or a table's `team:`
//! id from [`Fx::table`]).
//!
//! **Which lesson** (`key`): `"L1"` is `demo/L1`; anything holding a `/`
//! is a whole lesson id, `"{course}/{key}"`, whose course is the part
//! before the `/`.
#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};
use trainer::accounts::{User, UserRole};
use trainer::courses::assign::Assignment;
use trainer::courses::targets::Target;
use trainer::courses::visibility::Visibility;
use trainer::insights::{facts, Facts, Input, Open, TableMeta};
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};
use trainer::web::ModuleSet;

use crate::zips::{zip_course, Files};

/// The fixed computation time: every `ago_secs` is back from here.
pub const NOW: i64 = 1_800_000_000;
pub const DAY: i64 = 86_400;
/// The demo course's id, title and version.
pub const DEMO: &str = "demo";
pub const DEMO_TITLE: &str = "Demo Course";
pub const DEMO_VERSION: &str = "1.0.0";
/// Its lessons, in course order.
pub const LESSONS: [&str; 3] = ["L1", "L2", "L3"];
/// Its chapter's title.
pub const CHAPTER_TITLE: &str = "Start";
/// `L3`'s goal labels.
pub const L3_GOALS: [&str; 2] = ["First", "Second"];

/// How an attempt went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    /// `passed: false`, a wrong answer.
    Fail,
    /// `passed: true`. Only the attempt: [`Fx::pass`] also writes the
    /// `passed` event, as the check route does.
    Pass,
    /// `passed: false, blank: true`: nothing typed.
    Blank,
    /// `passed: false, fault: true`: the server couldn't run the check.
    Fault,
}

pub use Try::{Blank, Fail, Fault, Pass};

/// The demo course's files at `revisions` (`L1`, `L2`, `L3`).
pub fn demo_files(revisions: [u32; 3]) -> Files {
    let answer = |key: &str, rev: u32, expected: &str| {
        format!(
            "+++\nkey = \"{key}\"\nrevision = {rev}\nwork_area = \"answer\"\nproject = true\n\n\
             [check]\ntype = \"answer\"\nexpected = \"{expected}\"\n+++\n# Lesson {key}\n\n\
             ## Concept\n\nA colour.\n\n## Example\n\nGrass is green.\n\n## Try it\n\n\
             Type `{expected}`.\n\n## Check\n\nYour answer must equal `{expected}`.\n"
        )
    };
    let answers = |key: &str, rev: u32| {
        format!(
            "+++\nkey = \"{key}\"\nrevision = {rev}\nwork_area = \"answer\"\nproject = true\n\n\
             [check]\ntype = \"answers\"\n\n[[check.items]]\nlabel = \"{}\"\nexpected = \"one\"\n\n\
             [[check.items]]\nlabel = \"{}\"\nexpected = \"two\"\n+++\n# Lesson {key}\n\n\
             ## Concept\n\nTwo words.\n\n## Example\n\nOne, two.\n\n## Try it\n\n\
             Type `one`, then `two`.\n\n## Check\n\nEach box must hold its word.\n",
            L3_GOALS[0], L3_GOALS[1]
        )
    };
    let mut files: Files = vec![
        (
            "module.toml".into(),
            format!(
                "id = \"{DEMO}\"\nversion = \"{DEMO_VERSION}\"\ntitle = \"{DEMO_TITLE}\"\n\
                 kind = \"tech\"\nsummary = \"The Insights fixture course.\"\n"
            )
            .into_bytes(),
        ),
        (
            "01-start/_chapter.md".into(),
            format!("# {CHAPTER_TITLE}\n").into_bytes(),
        ),
        (
            "01-start/01-l1/lesson.md".into(),
            answer("L1", revisions[0], "red").into_bytes(),
        ),
        (
            "01-start/02-l2/lesson.md".into(),
            answer("L2", revisions[1], "green").into_bytes(),
        ),
        (
            "01-start/03-l3/lesson.md".into(),
            answers("L3", revisions[2]).into_bytes(),
        ),
        (
            "solutions/01-start/01-l1/answer.txt".into(),
            b"red\n".to_vec(),
        ),
        (
            "solutions/01-start/02-l2/answer.txt".into(),
            b"green\n".to_vec(),
        ),
        (
            "solutions/01-start/03-l3/answers.toml".into(),
            b"answers = [\"one\", \"two\"]\n".to_vec(),
        ),
    ];
    files.sort();
    files
}

/// The demo course as an uploadable zip (`demo/` at the top), at
/// `revisions`.
pub fn demo_zip(revisions: [u32; 3]) -> Vec<u8> {
    zip_course(&format!("{DEMO}/"), &demo_files(revisions))
}

/// Writes `files` under `dir` and loads the module there.
pub fn write_course(dir: &Path, files: &Files) -> Module {
    for (p, b) in files {
        let path = dir.join(p);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b).unwrap();
    }
    load_module(dir).expect("the fixture course loads")
}

/// A user made by [`Fx::user`]: their id is `id-{name}`.
pub fn user_id(name: &str) -> String {
    format!("id-{name}")
}

pub struct Fx {
    pub users: Vec<User>,
    /// Every event, in the order written (that order is `seq` order).
    pub events: Vec<Event>,
    pub opens: Vec<Open>,
    pub tables: Vec<TableMeta>,
    /// `L1`, `L2` and `L3`'s revisions in the loaded demo course.
    pub revisions: [u32; 3],
    /// Whether demo is loaded (a removed course isn't).
    pub demo_loaded: bool,
    /// Other loaded courses' files, by id.
    pub courses: Vec<(String, Files)>,
    pub visibility: HashMap<String, Option<Visibility>>,
    pub active_since: HashMap<String, i64>,
    pub removed: HashSet<String>,
    pub assignments: Vec<(Assignment, Vec<String>)>,
    /// The `module_version` stamped on events written from now on.
    pub event_version: String,
    pub rows_read_extra: usize,
    pub skipped_rows: usize,
    next: usize,
    dir: tempfile::TempDir,
}

impl Default for Fx {
    fn default() -> Self {
        Self::new()
    }
}

impl Fx {
    pub fn new() -> Self {
        Fx {
            users: Vec::new(),
            events: Vec::new(),
            opens: Vec::new(),
            tables: Vec::new(),
            revisions: [1, 1, 1],
            demo_loaded: true,
            courses: Vec::new(),
            visibility: HashMap::new(),
            active_since: HashMap::new(),
            removed: HashSet::new(),
            assignments: Vec::new(),
            event_version: DEMO_VERSION.to_string(),
            rows_read_extra: 0,
            skipped_rows: 0,
            next: 0,
            dir: tempfile::tempdir().unwrap(),
        }
    }

    /// Adds user `name` (id [`user_id`], display name `Name`) holding
    /// `roles`, and returns their id.
    pub fn user(&mut self, name: &str, roles: &[UserRole]) -> String {
        let mut roles = roles.to_vec();
        roles.sort();
        roles.dedup();
        let mut display: Vec<char> = name.chars().collect();
        if let Some(c) = display.first_mut() {
            *c = c.to_ascii_uppercase();
        }
        self.users.push(User {
            id: user_id(name),
            username: name.to_string(),
            display_name: display.into_iter().collect(),
            roles,
            team_id: None,
            created_at: NOW - 400 * DAY,
            disabled: false,
        });
        user_id(name)
    }

    /// A learner: [`Fx::user`] with the learner role only.
    pub fn learner(&mut self, name: &str) -> String {
        self.user(name, &[UserRole::Learner])
    }

    pub fn disable(&mut self, name: &str) {
        let u = self
            .users
            .iter_mut()
            .find(|u| u.username == name)
            .expect("a fixture user");
        u.disabled = true;
    }

    /// The learner id `who` names.
    pub fn id_of(&self, who: &str) -> String {
        match self.users.iter().find(|u| u.username == who) {
            Some(u) => u.id.clone(),
            None => who.to_string(),
        }
    }

    /// `(course, lesson id)` for `key`.
    fn lesson(key: &str) -> (String, String) {
        match key.split_once('/') {
            Some((course, _)) => (course.to_string(), key.to_string()),
            None => (DEMO.to_string(), format!("{DEMO}/{key}")),
        }
    }

    /// Appends one event and returns it as stored.
    pub fn event(
        &mut self,
        who: &str,
        key: &str,
        kind: EventKind,
        detail: Value,
        ago_secs: i64,
    ) -> Event {
        let (course, lesson_id) = Self::lesson(key);
        self.next += 1;
        let e = Event {
            event_id: format!("ev-{}", self.next),
            learner_id: self.id_of(who),
            device_id: "dev-fx".into(),
            module_id: course,
            module_version: self.event_version.clone(),
            lesson_id,
            kind,
            detail,
            at: NOW - ago_secs,
        };
        self.events.push(e.clone());
        e
    }

    /// A `learner_linked` event joining local profile `local_id` to user
    /// `user` (a username, or any id), recorded by the local profile, as a
    /// paired app records it.
    pub fn link(&mut self, local_id: &str, user: &str) {
        let server_id = self.id_of(user);
        self.next += 1;
        self.events.push(Event {
            event_id: format!("ev-{}", self.next),
            learner_id: local_id.to_string(),
            device_id: "dev-fx".into(),
            module_id: String::new(),
            module_version: String::new(),
            lesson_id: String::new(),
            kind: EventKind::LearnerLinked,
            detail: json!({"local_id": local_id, "server_id": server_id}),
            at: NOW - 500 * DAY,
        });
    }

    /// One attempt on `key`, as the check route writes it.
    pub fn attempt(&mut self, who: &str, key: &str, how: Try, ago_secs: i64) -> Event {
        let passed = how == Pass;
        let detail = json!({
            "passed": passed,
            "right": u32::from(passed),
            "of": 1,
            "optional_met": 0,
            "blank": how == Blank,
            "fault": how == Fault,
            "failures": if passed || how == Blank { json!([]) } else { json!(["wrong"]) },
        });
        self.event(who, key, EventKind::Attempt, detail, ago_secs)
    }

    /// One attempt on `key` whose `detail.revision` is `revision` as it is
    /// (any JSON: a number, or a malformed value a device might sync), as
    /// a Task 5 check route writes it.
    pub fn attempt_rev(
        &mut self,
        who: &str,
        key: &str,
        how: Try,
        revision: Value,
        ago_secs: i64,
    ) -> Event {
        let mut e = self.attempt(who, key, how, ago_secs);
        let stored = self.events.last_mut().expect("the attempt just written");
        stored.detail["revision"] = revision;
        e.detail = stored.detail.clone();
        e
    }

    /// A passing attempt and its `passed` event at `revision`, at the same
    /// time, as the check route writes them (ruling S9).
    pub fn pass(&mut self, who: &str, key: &str, revision: u32, ago_secs: i64) {
        self.attempt(who, key, Pass, ago_secs);
        self.pass_only(who, key, revision, ago_secs);
    }

    /// A `passed` event alone (a synced pass with no attempt beside it).
    pub fn pass_only(&mut self, who: &str, key: &str, revision: u32, ago_secs: i64) {
        self.event(
            who,
            key,
            EventKind::Passed,
            json!({"revision": revision}),
            ago_secs,
        );
    }

    /// Show answer on `key`, at the lesson's revision now.
    pub fn revealed(&mut self, who: &str, key: &str, ago_secs: i64) {
        let rev = self.revision_of(key);
        self.event(
            who,
            key,
            EventKind::Revealed,
            json!({"revision": rev}),
            ago_secs,
        );
    }

    /// The hint on `key`, at the lesson's revision now.
    pub fn hinted(&mut self, who: &str, key: &str, ago_secs: i64) {
        let rev = self.revision_of(key);
        self.event(
            who,
            key,
            EventKind::Hinted,
            json!({"revision": rev}),
            ago_secs,
        );
    }

    /// The server served `user` (a username) lesson `key`.
    pub fn open(&mut self, user: &str, key: &str, ago_secs: i64) {
        let (_, lesson_id) = Self::lesson(key);
        self.opens.push(Open {
            user_id: self.id_of(user),
            lesson_id,
            at: NOW - ago_secs,
        });
    }

    /// A new table in event `event_id` (a test event when `test`): its
    /// `team:` learner id.
    pub fn table(&mut self, event_id: &str, test: bool) -> String {
        let id = format!("team:t{}", self.tables.len() + 1);
        self.tables.push(TableMeta {
            learner_id: id.clone(),
            event_id: event_id.to_string(),
            test,
        });
        id
    }

    /// Seats user `name` at table `team_id` (a `team:` id from
    /// [`Fx::table`]), as an event's roster does.
    pub fn seat(&mut self, name: &str, team_id: &str) {
        let u = self
            .users
            .iter_mut()
            .find(|u| u.username == name)
            .expect("a fixture user");
        u.team_id = Some(team_id.trim_start_matches("team:").to_string());
    }

    /// A demo lesson's revision now (1 for a key of another course).
    pub fn revision_of(&self, key: &str) -> u32 {
        LESSONS
            .iter()
            .position(|k| *k == key)
            .map_or(1, |i| self.revisions[i])
    }

    /// Loads demo with lesson `key` at `revision` (an update or a
    /// rollback being activated).
    pub fn revise(&mut self, key: &str, revision: u32) {
        let i = LESSONS
            .iter()
            .position(|k| *k == key)
            .expect("a demo lesson");
        self.revisions[i] = revision;
    }

    /// Course `id` is removed: unloaded, its `cm_courses` row `removed`.
    pub fn remove_course(&mut self, id: &str) {
        self.removed.insert(id.to_string());
        if id == DEMO {
            self.demo_loaded = false;
        }
        self.courses.retain(|(c, _)| c != id);
    }

    /// Course `course`'s visibility rule (`None`: one that can't be read).
    pub fn hide(&mut self, course: &str, rule: Option<Visibility>) {
        self.visibility.insert(course.to_string(), rule);
    }

    /// A live assignment of `course` (`chapters` of it) reaching `people`
    /// (usernames), due `due_on`: its id.
    pub fn assign(
        &mut self,
        course: &str,
        chapters: Option<&[&str]>,
        people: &[&str],
        due_on: Option<&str>,
    ) -> String {
        let id = format!("as-{}", self.assignments.len() + 1);
        let reached: Vec<String> = people.iter().map(|p| self.id_of(p)).collect();
        self.assignments.push((
            Assignment {
                id: id.clone(),
                course: course.to_string(),
                chapters: chapters.map(|c| c.iter().map(|s| s.to_string()).collect()),
                target: Target::User(reached.first().cloned().unwrap_or_default()),
                due_on: due_on.map(str::to_string),
                assigned_by: None,
                assigned_at: NOW - 30 * DAY,
            },
            reached,
        ));
        id
    }

    /// The loaded modules: demo (unless removed), then the others.
    pub fn modules(&self) -> Vec<Module> {
        let mut out = Vec::new();
        if self.demo_loaded {
            let dir: PathBuf = self.dir.path().join(format!(
                "{DEMO}-{}-{}-{}",
                self.revisions[0], self.revisions[1], self.revisions[2]
            ));
            out.push(if dir.join("module.toml").is_file() {
                load_module(&dir).expect("the demo course loads")
            } else {
                write_course(&dir, &demo_files(self.revisions))
            });
        }
        for (id, files) in &self.courses {
            out.push(write_course(&self.dir.path().join(id), files));
        }
        out
    }

    pub fn input(&self) -> Input {
        Input {
            events: self.events.clone(),
            rows_read: self.events.len() + self.rows_read_extra,
            skipped_rows: self.skipped_rows,
            opens: self.opens.clone(),
            modules: Arc::new(ModuleSet {
                modules: self.modules(),
                load_errors: Vec::new(),
            }),
            visibility: self.visibility.clone(),
            active_since: self.active_since.clone(),
            removed: self.removed.clone(),
            users: self.users.clone(),
            assignments: self.assignments.clone(),
            tables: self.tables.clone(),
        }
    }

    pub fn facts(&self) -> Facts {
        facts(&self.input(), NOW)
    }
}
