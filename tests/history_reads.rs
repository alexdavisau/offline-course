//! R6 (Plan 2f Task 4): a request reads each acting identity's history
//! once, however many modules the library has, and the done counts keep
//! identity-set linking, event scope and lesson revisions.
//!
//! Server role. The learner Sam has a linked local profile (an identity
//! set of 2) and sits at a table of a running case-0 event, so the
//! library acts as Sam on every module but case-0 and as the table on it.

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use trainer::accounts::User;
use trainer::module::{Lesson, Module};
use trainer::progress::{Event, EventKind};

use events::{module, Ev, Server};

/// Sam's local profile, linked to the account.
const LOCAL: &str = "laptop-sam";

/// Every module in `modules/`, the library the server has.
fn all_modules() -> Vec<Module> {
    let mut dirs: Vec<_> = std::fs::read_dir(events::repo("modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").is_file())
        .collect();
    dirs.sort();
    dirs.iter()
        .map(|d| trainer::module::load_module(d).expect("module loads"))
        .collect()
}

struct Fixture {
    s: Server,
    sam: User,
    cookie: String,
    ev: Option<Ev>,
}

impl Fixture {
    /// `modules` as the library; Sam linked to [`LOCAL`] and, when
    /// `seated`, at the first table of a running case-0 event.
    async fn new(modules: Vec<Module>, seated: bool) -> Self {
        let s = Server::with_modules(modules, |_| {});
        let sam = s.learner("sam");
        let cookie = s.cookie(&sam);
        let any = s.state.modules.snapshot().modules[0].clone();
        s.state
            .store
            .append(&Event {
                event_id: "link-sam".into(),
                learner_id: LOCAL.into(),
                device_id: "laptop".into(),
                module_id: any.id.clone(),
                module_version: any.version.clone(),
                lesson_id: String::new(),
                kind: EventKind::LearnerLinked,
                detail: json!({"local_id": LOCAL, "server_id": sam.id}),
                at: 1,
            })
            .unwrap();
        assert_eq!(s.state.store.identity_set(&sam.id).unwrap().len(), 2);
        let ev = if seated {
            Some(s.case_event(&[&sam], json!({}), "running").await)
        } else {
            None
        };
        Fixture { s, sam, cookie, ev }
    }

    fn team(&self) -> String {
        self.ev.as_ref().expect("seated").team_learner(0)
    }

    fn module(&self, id: &str) -> Module {
        let set = self.s.state.modules.snapshot();
        set.modules.iter().find(|m| m.id == id).unwrap().clone()
    }

    fn reads(&self) -> u64 {
        self.s.state.store.history_reads()
    }

    /// The history reads `path` makes, and its answer.
    async fn reads_of(&self, path: &str) -> (u64, Value) {
        let before = self.reads();
        let (status, body) = self.s.send(&self.cookie, Method::GET, path, None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        (self.reads() - before, body)
    }

    fn pass(&self, n: &str, learner: &str, m: &Module, l: &Lesson, revision: u32) {
        let e = Event {
            event_id: format!("pass-{n}"),
            learner_id: learner.into(),
            device_id: "d".into(),
            module_id: m.id.clone(),
            module_version: m.version.clone(),
            lesson_id: m.lesson_id(l),
            kind: EventKind::Passed,
            detail: json!({ "revision": revision }),
            at: 10,
        };
        assert!(self.s.state.store.append(&e).unwrap());
    }
}

fn row<'a>(library: &'a Value, id: &str) -> &'a Value {
    library
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .unwrap_or_else(|| panic!("no {id} in {library}"))
}

/// The library acts as Sam (own view, the identity set) on seven modules
/// and as the table on case-0: two reads, not one per module.
#[tokio::test]
async fn library_reads_history_once_per_acting_identity() {
    let f = Fixture::new(all_modules(), true).await;
    let (reads, library) = f.reads_of("/api/modules").await;
    assert_eq!(
        library.as_array().unwrap().len(),
        all_modules().len(),
        "{library}"
    );
    assert_eq!(reads, 2, "own and team");

    // Fewer modules, same acting identities: still 2.
    let f = Fixture::new(vec![module("modules/case-0"), module("modules/sql")], true).await;
    let (reads, library) = f.reads_of("/api/modules").await;
    assert_eq!(library.as_array().unwrap().len(), 2, "{library}");
    assert_eq!(reads, 2, "own and team");

    // One module, the event's: only the table acts.
    let f = Fixture::new(vec![module("modules/case-0")], true).await;
    let (reads, _) = f.reads_of("/api/modules").await;
    assert_eq!(reads, 1, "team only");
}

#[tokio::test]
async fn library_reads_history_once_for_own_view() {
    let f = Fixture::new(all_modules(), false).await;
    let (reads, library) = f.reads_of("/api/modules").await;
    assert_eq!(
        library.as_array().unwrap().len(),
        all_modules().len(),
        "{library}"
    );
    assert_eq!(reads, 1);
}

#[tokio::test]
async fn lesson_reads_history_once() {
    let f = Fixture::new(all_modules(), true).await;
    let sql = f.module("sql");
    let own = &sql.lessons().next().unwrap().key;
    let (reads, body) = f.reads_of(&format!("/api/lessons/sql/{own}")).await;
    assert!(body.get("locked").is_none(), "{body}");
    assert_eq!(reads, 1, "own lesson");

    let case = f.module("case-0");
    let played = &case.chapters[1].lessons[0];
    assert_eq!(case.chapters[1].dir, "02-without-sql");
    let (reads, body) = f
        .reads_of(&format!("/api/lessons/case-0/{}", played.key))
        .await;
    assert!(body.get("hint").is_some(), "a member's lesson: {body}");
    assert_eq!(reads, 1, "member's lesson");
}

#[tokio::test]
async fn progress_reads_history_once() {
    let f = Fixture::new(all_modules(), true).await;
    let (reads, _) = f.reads_of("/api/progress").await;
    assert_eq!(reads, 1);
}

/// Linking, scope and revision, pinned on the library, the module page
/// and the lesson strip.
#[tokio::test]
async fn done_counts_unchanged() {
    let f = Fixture::new(all_modules(), true).await;
    let (sql, case) = (f.module("sql"), f.module("case-0"));
    let team = f.team();

    // Own view: a pass under the linked local id counts; one under the
    // account counts; one at an older revision doesn't.
    let ls: Vec<&Lesson> = sql.chapters[0].lessons.iter().take(3).collect();
    assert_eq!(ls.len(), 3);
    assert!(ls[2].revision >= 1, "a lesson with an older revision");
    f.pass("linked", LOCAL, &sql, ls[0], ls[0].revision);
    f.pass("own", &f.sam.id, &sql, ls[1], ls[1].revision);
    f.pass("old", &f.sam.id, &sql, ls[2], ls[2].revision - 1);
    // The table's passes never count in Sam's own view.
    f.pass("team-on-sql", &team, &sql, ls[2], ls[2].revision);

    // Event view: the table's in-scope pass counts; its pass out of
    // scope doesn't, nor does Sam's own in-scope pass.
    let played = &case.chapters[1].lessons;
    // `upstream`, in the with-SQL chapter: not part of the event (its
    // first lesson is, as the brief the played ones build on).
    let outside = &case.chapters[0].lessons[1];
    assert_eq!(case.chapters[0].dir, "01-the-case");
    f.pass("team-played", &team, &case, &played[0], played[0].revision);
    f.pass("team-outside", &team, &case, outside, outside.revision);
    f.pass(
        "sam-played",
        &f.sam.id,
        &case,
        &played[1],
        played[1].revision,
    );
    f.pass("local-played", LOCAL, &case, &played[2], played[2].revision);

    let (_, library) = f.reads_of("/api/modules").await;
    assert_eq!(row(&library, "sql")["done"], 2, "{library}");
    assert_eq!(row(&library, "sql")["total"], sql.lessons().count());
    // The event's lessons, as the module page lists them.
    let (_, page) = f.reads_of("/api/modules/case-0").await;
    let in_scope: Vec<&Value> = page["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["lessons"].as_array().unwrap())
        .collect();
    assert!(in_scope.iter().all(|l| l["key"] != outside.key.as_str()));
    assert!(in_scope.len() < case.lessons().count());
    let page_done: Vec<&Value> = in_scope
        .iter()
        .filter(|l| l["done"] == true)
        .map(|l| &l["key"])
        .collect();
    assert_eq!(page_done, [&json!(played[0].key)], "{page}");
    assert_eq!(row(&library, "case-0")["done"], 1, "{library}");
    assert_eq!(row(&library, "case-0")["total"], in_scope.len());
    for m in library.as_array().unwrap() {
        if m["id"] != "sql" && m["id"] != "case-0" {
            assert_eq!(m["done"], 0, "{m}");
        }
    }

    // The lesson strip agrees, own and member.
    let (_, lesson) = f.reads_of(&format!("/api/lessons/sql/{}", ls[0].key)).await;
    let done: Vec<bool> = lesson["chapter"]["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .take(3)
        .map(|l| l["done"].as_bool().unwrap())
        .collect();
    assert_eq!(done, [true, true, false], "{lesson}");
    let (_, lesson) = f
        .reads_of(&format!("/api/lessons/case-0/{}", played[0].key))
        .await;
    let done: Vec<bool> = lesson["chapter"]["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .take(3)
        .map(|l| l["done"].as_bool().unwrap())
        .collect();
    assert_eq!(done, [true, false, false], "{lesson}");
}

/// One table row that doesn't read (detail that isn't JSON) is left out
/// on the library and the module page, as on the lesson page: never a
/// 500 (R6 review, M3).
#[tokio::test]
async fn an_unreadable_team_row_never_fails_a_page() {
    let f = Fixture::new(all_modules(), true).await;
    let case = f.module("case-0");
    let played = &case.chapters[1].lessons;
    let team = f.team();
    f.pass("team-played", &team, &case, &played[0], played[0].revision);
    let raw = rusqlite::Connection::open(f.s.db_path()).unwrap();
    raw.execute(
        "INSERT INTO events (event_id, learner_id, device_id, module_id, module_version, \
         lesson_id, kind, detail, at, seq) VALUES ('garbled', ?1, 'd', 'case-0', ?2, ?3, \
         'passed', 'not json', 11, (SELECT COALESCE(MAX(seq), 0) + 1 FROM events))",
        rusqlite::params![team, case.version, case.lesson_id(&played[1])],
    )
    .unwrap();

    let (_, library) = f.reads_of("/api/modules").await;
    assert_eq!(row(&library, "case-0")["done"], 1, "{library}");
    let (_, page) = f.reads_of("/api/modules/case-0").await;
    let done: Vec<&Value> = page["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|c| c["lessons"].as_array().unwrap())
        .filter(|l| l["done"] == true)
        .map(|l| &l["key"])
        .collect();
    assert_eq!(done, [&json!(played[0].key)], "{page}");
    let (_, lesson) = f
        .reads_of(&format!("/api/lessons/case-0/{}", played[0].key))
        .await;
    assert_eq!(lesson["chapter"]["lessons"][0]["done"], true, "{lesson}");
}
