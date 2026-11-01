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
//!
//! **Store-backed** (Task 6, ruling B5): [`TestServer`] is a server-role
//! app with an importing library and a manual clock, and
//! [`Fx::load`] writes the same fixture into its stores, so the read path
//! (`trainer::insights::read::gather`) folds to the same numbers as
//! [`Fx::facts`].
#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::extract::connect_info::MockConnectInfo;
use axum::Router;
use rusqlite::params;
use serde_json::{json, Value};
use trainer::accounts::{unix_seconds, Clock, ManualClock, User, UserRole};
use trainer::courses::assign::Assignment;
use trainer::courses::targets::Target;
use trainer::courses::visibility::Visibility;
use trainer::courses::{layout, CourseStore, InstallPlan, Origin};
use trainer::eventmode::settings::EventSettings;
use trainer::insights::{facts, Facts, Input, Open, TableMeta};
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::{app, AppState, LibrarySource, ModuleSet, SharedModules};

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

/// `files` with `module.toml`'s `version` set to `version` (an update of
/// the same course).
pub fn with_version(files: &Files, version: &str) -> Files {
    files
        .iter()
        .map(|(p, b)| {
            if p != "module.toml" {
                return (p.clone(), b.clone());
            }
            let text = String::from_utf8(b.clone()).unwrap();
            let lines: Vec<String> = text
                .lines()
                .map(|l| {
                    if l.starts_with("version = ") {
                        format!("version = \"{version}\"")
                    } else {
                        l.to_string()
                    }
                })
                .collect();
            (p.clone(), format!("{}\n", lines.join("\n")).into_bytes())
        })
        .collect()
}

/// The clock a [`TestServer`] starts at: well before every fixture time,
/// so [`Fx::load`] can install each course at its `active_since`.
pub const SERVER_START: i64 = NOW - 1000 * DAY;

/// A server-role app whose library takes imports (no `--modules`
/// folder unless given), on a scratch data directory and a manual clock
/// starting at [`SERVER_START`].
pub struct TestServer {
    pub app: Router,
    pub state: AppState,
    pub clock: Arc<ManualClock>,
    pub courses: Arc<CourseStore>,
    pub log: Arc<Mutex<Vec<String>>>,
    pub data: PathBuf,
    _tmp: tempfile::TempDir,
}

impl Default for TestServer {
    fn default() -> Self {
        Self::new()
    }
}

impl TestServer {
    pub fn new() -> Self {
        Self::with_bundled(None)
    }

    /// With `bundled` as the server's `--modules` folder.
    pub fn with_bundled(bundled: Option<PathBuf>) -> Self {
        Self::with_options(bundled, Default::default())
    }

    /// With `bundled` as the `--modules` folder, and facilitators managing
    /// courses by `scope` (`--facilitator-course-scope`).
    pub fn with_options(
        bundled: Option<PathBuf>,
        scope: trainer::courses::policy::FacilitatorScope,
    ) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let clock = Arc::new(ManualClock::new(
            UNIX_EPOCH + Duration::from_secs(SERVER_START as u64),
        ));
        let courses =
            Arc::new(CourseStore::open(&data.join("progress.db"), clock.clone()).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: bundled.clone(),
            data_dir: data.clone(),
            courses: courses.clone(),
        });
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec!["http://192.168.1.22:8747".parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.clone(),
            modules_dir: bundled,
            facilitator_course_scope: scope,
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock: clock.clone(),
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        TestServer {
            app,
            state,
            clock,
            courses,
            log,
            data,
            _tmp: tmp,
        }
    }

    pub fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    /// The clock now, in Unix seconds.
    pub fn now(&self) -> i64 {
        unix_seconds(self.clock.now())
    }

    /// Moves the clock forward to `t` (never back).
    pub fn set_to(&self, t: i64) {
        let now = self.now();
        assert!(t >= now, "the clock only moves forward ({now} -> {t})");
        self.clock.advance(Duration::from_secs((t - now) as u64));
    }

    pub fn advance(&self, secs: u64) {
        self.clock.advance(Duration::from_secs(secs));
    }

    /// A raw connection to the scratch `progress.db`.
    pub fn raw(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.data.join("progress.db")).unwrap()
    }

    /// Installs and activates the course `files` describe (its id and
    /// version from `module.toml`) at the clock's time, and reloads.
    pub fn install(&self, files: &Files) {
        let staged_id = |key: &str| -> String {
            let toml = files
                .iter()
                .find(|(p, _)| p == "module.toml")
                .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
                .expect("a module.toml");
            toml.lines()
                .find_map(|l| l.strip_prefix(&format!("{key} = \"")))
                .and_then(|r| r.strip_suffix('"'))
                .expect("the key")
                .to_string()
        };
        let (id, version) = (staged_id("id"), staged_id("version"));
        let plan = self
            .courses
            .plan_install_files(&id, &version, files, &Origin::Upload, &HashSet::new())
            .unwrap();
        if plan != InstallPlan::NoOp {
            let staged = layout::stage(&self.data, &id, &version, files).unwrap();
            layout::commit(staged, &self.data).unwrap();
            self.courses
                .record_install(
                    &id,
                    &version,
                    &plan,
                    &Origin::Upload,
                    &json!({}),
                    Some("u-admin"),
                )
                .unwrap();
        }
        self.courses
            .activate(&id, &version, Some("u-admin"))
            .unwrap();
        self.state.modules.reload();
    }
}

impl Fx {
    /// Writes this fixture into `ts`'s stores (ruling B5): the users (the
    /// `users` table `AccountStore` reads, with these exact ids), the
    /// events (`ProgressStore`, in order, so `seq` order is this order),
    /// the opens, the loaded courses (installed and activated, each at its
    /// [`Fx::active_since`] when it has one, in time order), the removed
    /// course rows, the visibility rules (`None` as a rule that doesn't
    /// read), the live assignments (to a user, or to a group when one
    /// reaches several people) and the event tables. The clock ends at
    /// [`NOW`].
    ///
    /// `rows_read_extra` and `skipped_rows` aren't written: a test that
    /// needs an unreadable row writes it with raw SQL.
    pub fn load(&self, ts: &TestServer) {
        let raw = ts.raw();
        // Users.
        for u in &self.users {
            raw.execute(
                "INSERT INTO users (id, username, username_key, display_name, password_hash, \
                 team_id, created_at, disabled) VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7)",
                params![
                    u.id,
                    u.username,
                    trainer::accounts::username_key(&u.username),
                    u.display_name,
                    u.team_id,
                    u.created_at,
                    u.disabled
                ],
            )
            .unwrap();
            for r in &u.roles {
                raw.execute(
                    "INSERT INTO user_roles (user_id, role) VALUES (?1, ?2)",
                    params![u.id, r.as_str()],
                )
                .unwrap();
            }
        }
        // Events and opens.
        ts.state.store.append_all(&self.events).unwrap();
        for o in &self.opens {
            raw.execute(
                "INSERT INTO lesson_opens (user_id, lesson_id, opened_at) VALUES (?1, ?2, ?3)",
                params![o.user_id, o.lesson_id, o.at],
            )
            .unwrap();
        }
        // Loaded courses, in time order.
        let mut loaded: Vec<(i64, Files)> = Vec::new();
        if self.demo_loaded {
            let at = self.active_since.get(DEMO).copied().unwrap_or(ts.now());
            loaded.push((at, demo_files(self.revisions)));
        }
        for (id, files) in &self.courses {
            let at = self.active_since.get(id).copied().unwrap_or(ts.now());
            loaded.push((at, files.clone()));
        }
        loaded.sort_by_key(|(at, _)| *at);
        for (at, files) in &loaded {
            ts.set_to(*at);
            ts.install(files);
        }
        // Removed course rows.
        for id in &self.removed {
            raw.execute(
                "INSERT INTO cm_courses (id, source_id, active_version, state, imported_at) \
                 VALUES (?1, NULL, NULL, 'removed', ?2)",
                params![id, SERVER_START],
            )
            .unwrap();
        }
        // Visibility rules.
        for (id, rule) in &self.visibility {
            let json = match rule {
                Some(v) => serde_json::to_string(v).unwrap(),
                None => r#"{"mode":"no-such-mode"}"#.to_string(),
            };
            raw.execute(
                "UPDATE cm_courses SET visibility_json = ?2 WHERE id = ?1",
                params![id, json],
            )
            .unwrap();
        }
        // Assignments.
        for (a, reached) in &self.assignments {
            let (kind, target) = if reached.len() == 1 {
                ("user", reached[0].clone())
            } else {
                let g = format!("grp-{}", a.id);
                raw.execute(
                    "INSERT INTO cm_groups (id, name, created_by, created_at) \
                     VALUES (?1, ?1, NULL, ?2)",
                    params![g, SERVER_START],
                )
                .unwrap();
                for uid in reached {
                    raw.execute(
                        "INSERT INTO cm_group_members (group_id, user_id, added_by, added_at) \
                         VALUES (?1, ?2, NULL, ?3)",
                        params![g, uid, SERVER_START],
                    )
                    .unwrap();
                }
                ("group", g)
            };
            raw.execute(
                "INSERT INTO cm_assignments (id, course_id, chapters_json, target_kind, \
                 target_id, due_on, assigned_by, assigned_at, removed_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULL, ?7, NULL)",
                params![
                    a.id,
                    a.course,
                    a.chapters
                        .as_ref()
                        .map(|c| serde_json::to_string(c).unwrap()),
                    kind,
                    target,
                    a.due_on,
                    a.assigned_at
                ],
            )
            .unwrap();
        }
        // Event tables.
        let mut made: BTreeSet<String> = BTreeSet::new();
        for (i, t) in self.tables.iter().enumerate() {
            if made.insert(t.event_id.clone()) {
                let settings = EventSettings {
                    test: t.test,
                    ..EventSettings::default()
                };
                raw.execute(
                    "INSERT INTO em_events (id, title, module_id, module_version, settings_json, \
                     state, created_by, created_at, version) \
                     VALUES (?1, ?1, ?2, ?3, ?4, 'closed', 'fx', ?5, 1)",
                    params![
                        t.event_id,
                        DEMO,
                        DEMO_VERSION,
                        serde_json::to_string(&settings).unwrap(),
                        SERVER_START + made.len() as i64
                    ],
                )
                .unwrap();
            }
            raw.execute(
                "INSERT INTO em_teams (id, event_id, name, position, learner_id, created_at) \
                 VALUES (?1, ?2, ?1, ?3, ?4, ?5)",
                params![
                    t.learner_id.trim_start_matches("team:"),
                    t.event_id,
                    i as i64 + 1,
                    t.learner_id,
                    SERVER_START
                ],
            )
            .unwrap();
        }
        ts.set_to(NOW.max(ts.now()));
    }
}

/// When `t` is, as a `SystemTime` (for a fixture time).
pub fn at(t: i64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(t as u64)
}

// ------------------------------------------------------- routes (Task 7)

/// The learner text example 8 plants: none of it may leave the server.
pub const ZEBRA: &str = "ZEBRA-7731";
/// `path` with query `q` added: after `?`, or `&` when it has a query
/// already; `path` as it is when `q` is empty.
pub fn with_query(path: &str, q: &str) -> String {
    if q.is_empty() {
        path.to_string()
    } else if path.contains('?') {
        format!("{path}&{q}")
    } else {
        format!("{path}?{q}")
    }
}

/// A lesson CSV's parts (`?part=`), one table each.
pub const LESSON_PARTS: [&str; 3] = ["figures", "reasons", "stuck"];
/// A course that was removed while it still had events (example 10).
pub const RETIRED: &str = "retired-course";

/// One `cm_log` row: `(action, actor, course, outcome, data)`.
pub type LogRow = (String, Option<String>, Option<String>, String, Value);

/// One answer from [`TestServer::send`].
pub struct Reply {
    pub status: axum::http::StatusCode,
    pub headers: axum::http::HeaderMap,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn text(&self) -> String {
        String::from_utf8(self.body.clone()).expect("a UTF-8 body")
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body)
            .unwrap_or_else(|e| panic!("not JSON ({e}): {}", self.text()))
    }

    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .get(name)
            .map(|v| v.to_str().unwrap().to_string())
    }
}

impl TestServer {
    /// A `Cookie` header for a new session of the user with id `user_id`
    /// (one [`Fx::load`] wrote, or one made through the account store).
    pub fn cookie(&self, user_id: &str) -> String {
        let (secret, _) = self.server().sessions.create(user_id).unwrap();
        format!("{}={secret}", trainer::web::auth::SESSION_COOKIE)
    }

    /// `method path` from the LAN origin, as `cookie`, with a JSON `body`.
    pub async fn send(
        &self,
        method: axum::http::Method,
        path: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> Reply {
        use http_body_util::BodyExt;
        use tower::ServiceExt;
        let mut req = axum::http::Request::builder()
            .method(method)
            .uri(path)
            .header("host", "192.168.1.22:8747")
            .header("origin", "http://192.168.1.22:8747");
        if let Some(c) = cookie {
            req = req.header("cookie", c);
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(axum::body::Body::from(b.to_string())),
            None => req.body(axum::body::Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        Reply {
            status,
            headers,
            body,
        }
    }

    pub async fn get(&self, path: &str, cookie: &str) -> Reply {
        self.send(axum::http::Method::GET, path, Some(cookie), None)
            .await
    }

    /// The `cm_log` rows written so far, as `(action, actor, course, outcome,
    /// data)`, oldest first.
    pub fn cm_log(&self) -> Vec<LogRow> {
        let raw = self.raw();
        let mut stmt = raw
            .prepare(
                "SELECT action, actor_user_id, course_id, outcome, data_json FROM cm_log \
                 ORDER BY seq",
            )
            .unwrap();
        stmt.query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                serde_json::from_str(&r.get::<_, String>(4)?).unwrap(),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
}

/// A failed attempt on `key` whose `failures` are `failures` as they are.
pub fn failed(fx: &mut Fx, who: &str, key: &str, failures: Value, ago_secs: i64) {
    fx.event(
        who,
        key,
        EventKind::Attempt,
        json!({"passed": false, "right": 0, "of": 1, "optional_met": 0,
               "blank": false, "fault": false, "failures": failures}),
        ago_secs,
    );
}

/// The full fixture set for the routes (Task 7): every kind of person and
/// play the examples name, over `demo`, plus a removed course with events.
///
/// - `ada` (admin) and `fay` (facilitator and learner): staff;
/// - `ana` finishes demo, with opens; `ben` (and his linked laptop) has L1
///   and L2; `eve` is Stuck on L2, with the sentinel in her failures; `gus`
///   is Stuck on L3 by Show answer; `hana` needed the answer on L3 and
///   took the hint on L1; `hal` Stopped 15 days ago; `ivy` has an
///   assignment and nothing else; `mal`'s display name is a formula;
/// - `sync-smoke` is disabled, with one synced pass (example 7);
/// - a real table passes L1 to L3 (Cara seated), a test table plays L1;
/// - assignments: ana, ben and ivy, the whole course, due 2026-10-30.
pub fn full_fixture() -> Fx {
    let mut fx = Fx::new();
    fx.user("ada", &[UserRole::Admin]);
    fx.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
    for n in [
        "ana", "ben", "cara", "eve", "gus", "hana", "hal", "ivy", "mal",
    ] {
        fx.learner(n);
    }
    fx.learner("sync-smoke");
    fx.disable("sync-smoke");
    fx.users
        .iter_mut()
        .find(|u| u.username == "mal")
        .unwrap()
        .display_name = "=HYPERLINK(\"x\")".into();
    fx.active_since.insert(DEMO.into(), NOW - 60 * DAY);
    // Ana finishes, with opens.
    for (i, k) in LESSONS.iter().enumerate() {
        fx.open("ana", k, 4 * DAY - i as i64 * 600 + 300);
        fx.pass("ana", k, 1, 4 * DAY - i as i64 * 600);
    }
    // Ben: his linked laptop passes L1 offline; he passes L2.
    fx.link("laptop-ben", "ben");
    fx.pass("laptop-ben", "L1", 1, 9 * DAY);
    fx.pass("ben", "L2", 1, 8 * DAY);
    // Eve: three failures on L2, each with learner text in it.
    let z = ZEBRA;
    failed(
        &mut fx,
        "eve",
        "L2",
        json!([format!("you answered \"{z}\", which isn't right")]),
        3 * DAY,
    );
    failed(
        &mut fx,
        "eve",
        "L2",
        json!([format!(
            "practice.txt line 1 should be \"green\" but is \"{z}\""
        )]),
        3 * DAY - 60,
    );
    failed(
        &mut fx,
        "eve",
        "L2",
        json!([format!("unexpected row (1, '{z}')")]),
        3 * DAY - 120,
    );
    failed(
        &mut fx,
        "eve",
        "L2",
        json!([format!("the check script crashed: ValueError: {z}")]),
        3 * DAY - 180,
    );
    // Synced free text, and an invented goal, on L3.
    failed(&mut fx, "gus", "L3", json!([z]), 2 * DAY);
    failed(
        &mut fx,
        "gus",
        "L3",
        json!([format!("Goal X: {z}")]),
        2 * DAY - 60,
    );
    fx.revealed("gus", "L3", 2 * DAY - 120);
    // Hana: the hint on L1; Show answer on L3, then a pass.
    fx.hinted("hana", "L1", 6 * DAY);
    fx.pass("hana", "L1", 1, 6 * DAY - 60);
    fx.revealed("hana", "L3", 5 * DAY);
    fx.pass("hana", "L3", 1, 5 * DAY - 60);
    // Hal: started, then nothing for 15 days.
    fx.attempt("hal", "L1", Fail, 15 * DAY);
    // Mal: Stuck on L1 (three tries), so the formula name is in a
    // lesson's stuck list too.
    for i in 0..3 {
        fx.attempt("mal", "L1", Fail, DAY - i * 60);
    }
    // Example 7.
    fx.pass("sync-smoke", "L1", 1, DAY);
    // Staff work counts only with "Include staff".
    fx.pass("fay", "L1", 1, 2 * DAY);
    // Tables: a real one passes everything, a test one plays L1.
    let t1 = fx.table("ev-real", false);
    let t2 = fx.table("ev-test", true);
    fx.seat("cara", &t1);
    for k in LESSONS {
        fx.pass(&t1, k, 1, 7 * DAY);
    }
    fx.attempt(&t2, "L1", Fail, 7 * DAY);
    // A removed course that still has events (example 10).
    fx.remove_course(RETIRED);
    fx.attempt("ana", &format!("{RETIRED}/x"), Fail, 30 * DAY);
    // Assignments.
    for n in ["ana", "ben", "ivy"] {
        fx.assign(DEMO, None, &[n], Some("2026-10-30"));
    }
    fx
}

/// Every Insights GET over demo: Courses, the demo funnel, each demo
/// lesson, People and People for demo, each under every combination of
/// the two flags, as JSON and then as CSV (a lesson's CSV by default and
/// as each of its parts).
pub fn insights_gets() -> Vec<String> {
    let mut base = vec![
        "/api/manage/insights/courses".to_string(),
        format!("/api/manage/insights/courses/{DEMO}"),
    ];
    for k in LESSONS {
        base.push(format!("/api/manage/insights/courses/{DEMO}/lessons/{k}"));
    }
    base.push("/api/manage/insights/people".into());
    base.push(format!("/api/manage/insights/people?course={DEMO}"));
    let mut out = Vec::new();
    for b in base {
        for flags in [
            "",
            "include_disabled=true",
            "include_staff=true",
            "include_disabled=true&include_staff=true",
        ] {
            let p = with_query(&b, flags);
            out.push(p.clone());
            out.push(with_query(&p, "format=csv"));
            // A lesson's CSV is three tables, one per file.
            if b.contains("/lessons/") {
                for part in LESSON_PARTS {
                    out.push(with_query(&p, &format!("format=csv&part={part}")));
                }
            }
        }
    }
    out
}
