//! The server-only `lesson_opens` record (Plan 2g Task 4, spec §3.9):
//! the lesson route records a person's own lesson open at most once per
//! lesson per rolling 24 h, never for a manager, a table's view or a
//! locked card, and never as an event.
//!
//! Server role, on the shared event test server and its manual clock.

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use trainer::accounts::{unix_seconds, Clock, User, UserRole};
use trainer::insights::{Open, OPEN_WINDOW};

use events::{send, Server};

/// A play lesson of case-0 (an event module when Sam is seated).
const CLUE: &str = "fresh-but-frozen-no-sql";
/// case-0's gated lesson: a locked card while the event runs.
const GATED_KEY: &str = "five-decisions";

fn path(module: &str, key: &str) -> String {
    format!("/api/lessons/{module}/{key}")
}

/// The first lesson of the `events` fixture module, as `(key, lesson id)`.
fn events_lesson(s: &Server) -> (String, String) {
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "events").unwrap();
    let l = m.lessons().next().unwrap();
    (l.key.clone(), m.lesson_id(l))
}

fn case0_id(s: &Server, key: &str) -> String {
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "case-0").unwrap();
    m.lesson_id(m.lesson(key).unwrap())
}

fn opens(s: &Server) -> Vec<Open> {
    s.state
        .store
        .opens_page(0, 10_000)
        .unwrap()
        .into_iter()
        .map(|(_, o)| o)
        .collect()
}

fn now(s: &Server) -> i64 {
    unix_seconds(s.clock.now())
}

async fn get(s: &Server, cookie: &str, p: &str) -> Value {
    let (status, body) = s.send(cookie, Method::GET, p, None).await;
    assert_eq!(status, StatusCode::OK, "{p}: {body}");
    body
}

/// Rows in the `events` table, read straight from the database.
fn event_rows(s: &Server) -> i64 {
    let conn = rusqlite::Connection::open(s.db_path()).unwrap();
    conn.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))
        .unwrap()
}

/// Kim, a learner, and her cookie.
fn new_kim(s: &Server) -> (User, String) {
    let kim = s.learner("kim");
    let c = s.cookie(&kim);
    (kim, c)
}

#[tokio::test]
async fn ex15_one_open_per_rolling_day() {
    // (a) Three GETs within 24 h store one row; one at exactly
    // `first + OPEN_WINDOW` stores a second (the window is the preceding
    // 86 400 s, exclusive of its start).
    let s = Server::new();
    let (kim, c) = new_kim(&s);
    let (key, id) = events_lesson(&s);
    let p = path("events", &key);
    let first = now(&s);
    get(&s, &c, &p).await;
    s.clock.advance(Duration::from_secs(60));
    get(&s, &c, &p).await;
    s.clock.advance(Duration::from_secs(86_400 - 60 - 1));
    get(&s, &c, &p).await;
    assert_eq!(
        opens(&s),
        [Open {
            user_id: kim.id.clone(),
            lesson_id: id.clone(),
            at: first
        }]
    );
    s.clock.advance(Duration::from_secs(1));
    assert_eq!(now(&s), first + OPEN_WINDOW);
    get(&s, &c, &p).await;
    let at: Vec<i64> = opens(&s).iter().map(|o| o.at).collect();
    assert_eq!(at, [first, first + OPEN_WINDOW]);

    // (b) After only the first open, a GET 24 h and 1 s later stores a
    // second (spec example 15).
    let s = Server::new();
    let (_, c) = new_kim(&s);
    let first = now(&s);
    get(&s, &c, &p).await;
    s.clock.advance(Duration::from_secs(86_400 + 1));
    get(&s, &c, &p).await;
    let at: Vec<i64> = opens(&s).iter().map(|o| o.at).collect();
    assert_eq!(at, [first, first + 86_400 + 1]);

    // Per lesson: another lesson opened in the window gets its own row.
    let other = case0_id(&s, CLUE);
    get(&s, &c, &path("case-0", CLUE)).await;
    let lessons: Vec<String> = opens(&s).into_iter().map(|o| o.lesson_id).collect();
    assert_eq!(lessons, [id.clone(), id, other]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_opens_record_once() {
    let s = Server::new();
    let (kim, c) = new_kim(&s);
    let (key, id) = events_lesson(&s);
    let p = path("events", &key);
    let tasks: Vec<_> = (0..8)
        .map(|_| {
            let (app, c, p) = (s.app.clone(), c.clone(), p.clone());
            tokio::spawn(async move { send(&app, Some(&c), Method::GET, &p, None).await })
        })
        .collect();
    for t in tasks {
        let (status, body) = t.await.unwrap();
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    assert_eq!(
        opens(&s),
        [Open {
            user_id: kim.id,
            lesson_id: id,
            at: now(&s)
        }]
    );
}

#[tokio::test]
async fn managers_and_tables_record_nothing() {
    let s = Server::new();
    let (key, _) = events_lesson(&s);
    let own = path("events", &key);
    // Anyone holding admin or facilitator, with or without learner (D5).
    for (i, roles) in [
        &[UserRole::Admin][..],
        &[UserRole::Learner, UserRole::Admin],
        &[UserRole::Facilitator],
        &[UserRole::Learner, UserRole::Facilitator],
    ]
    .into_iter()
    .enumerate()
    {
        let u = s.user_with(&format!("staff{i}"), roles);
        let c = s.cookie(&u);
        get(&s, &c, &own).await;
        get(&s, &c, &path("case-0", CLUE)).await;
    }
    get(&s, &s.fay_cookie.clone(), &own).await;
    assert_eq!(opens(&s), []);

    // A seated member on the running case: the table's view of a play
    // lesson and the locked card store nothing.
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let _ev = s.case_event(&[&sam], json!({}), "running").await;
    let body = get(&s, &c, &path("case-0", CLUE)).await;
    assert!(body["html"].is_string(), "{body}");
    let body = get(&s, &c, &path("case-0", GATED_KEY)).await;
    assert_eq!(body["locked"], true, "{body}");
    assert_eq!(opens(&s), []);

    // The same member's own lesson elsewhere still records.
    get(&s, &c, &own).await;
    let who: Vec<String> = opens(&s).into_iter().map(|o| o.user_id).collect();
    assert_eq!(who, [sam.id]);
}

#[tokio::test]
async fn opens_are_not_events() {
    let s = Server::new();
    let (kim, c) = new_kim(&s);
    let (key, _) = events_lesson(&s);
    let p = path("events", &key);
    let ids = s.state.store.identity_set(&kim.id).unwrap();
    let rows = event_rows(&s);

    // A GET's history reads are one, whether it records an open (the
    // first) or not (the second, inside the window): the write reads no
    // history (ruling M22).
    let before = s.state.store.history_reads();
    get(&s, &c, &p).await;
    let recording = s.state.store.history_reads() - before;
    assert_eq!(opens(&s).len(), 1);
    let before = s.state.store.history_reads();
    get(&s, &c, &p).await;
    let not_recording = s.state.store.history_reads() - before;
    assert_eq!(opens(&s).len(), 1);
    assert_eq!((recording, not_recording), (1, 1));

    // No event row, and nothing for a pull.
    assert_eq!(event_rows(&s), rows);
    assert!(s.state.store.events_for(&kim.id).unwrap().is_empty());
    assert!(s
        .state
        .store
        .events_after(&ids, 0, 100_000)
        .unwrap()
        .events
        .is_empty());
}

/// D4: an open that can't be recorded never blocks the lesson.
#[tokio::test]
async fn failed_open_still_serves_the_lesson() {
    let s = Server::new();
    let (_, c) = new_kim(&s);
    let (key, _) = events_lesson(&s);
    let conn = rusqlite::Connection::open(s.db_path()).unwrap();
    conn.execute_batch("DROP TABLE lesson_opens").unwrap();
    let body = get(&s, &c, &path("events", &key)).await;
    assert!(body["html"].is_string(), "{body}");
    assert!(s.state.store.opens_page(0, 10).is_err());
}

/// Minor 3: an open inside the window is a plain read, so another
/// connection holding the write lock neither delays nor fails the GET.
#[tokio::test]
async fn open_inside_the_window_takes_no_write_lock() {
    let s = Server::new();
    let (_, c) = new_kim(&s);
    let (key, _) = events_lesson(&s);
    let p = path("events", &key);
    get(&s, &c, &p).await;
    assert_eq!(opens(&s).len(), 1);

    let other = rusqlite::Connection::open(s.db_path()).unwrap();
    other.execute_batch("BEGIN IMMEDIATE").unwrap();
    s.clock.advance(Duration::from_secs(60));
    let started = std::time::Instant::now();
    let body = get(&s, &c, &p).await;
    let elapsed = started.elapsed();
    assert!(body["html"].is_string(), "{body}");
    assert!(elapsed < Duration::from_secs(1), "GET waited {elapsed:?}");
    assert_eq!(opens(&s).len(), 1);

    other.execute_batch("ROLLBACK").unwrap();
    s.clock.advance(Duration::from_secs(OPEN_WINDOW as u64));
    get(&s, &c, &p).await;
    assert_eq!(opens(&s).len(), 2);
}
