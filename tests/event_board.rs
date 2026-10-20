//! The facilitator's live board (Plan 2d Task 7): lesson dots, solve
//! places, the change token and its cache (an unchanged poll scores
//! nothing), presence from member status polls, unseated members, and
//! the time budget. The pure half drives `board::build` with its own
//! sources and scorers; the route half drives the server on the event
//! fixture (play `01-warm-up`: `first`, `second`, the accusation
//! `finale`; gated `03-debrief`: `review`). Modules are read in place.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use trainer::accounts::User;
use trainer::eventmode::board::{self, BoardCache, Person, Poll, Source, Stamp};
use trainer::eventmode::presence::{Presence, ACTIVE_SECS, SWEEP_SECS};
use trainer::eventmode::score::{score, Leaderboard, TeamId};
use trainer::eventmode::{
    BonusMode, Event as EmEvent, EventSettings, EventState, LogKind, LogRow, Team,
};
use trainer::module::{load_module, Module};
use trainer::progress::{Event, EventKind};

#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;

use events::{Ev, Server};

// ------------------------------------------------------------ pure half

const SERVER: &str = "server-device";
const RUNNING: i64 = 1_000;

fn fixture() -> (Module, EventSettings) {
    let m = load_module(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events/events"),
    )
    .unwrap();
    let s = EventSettings::default_for(&m, false);
    (m, s)
}

fn teams(n: usize) -> Vec<Team> {
    (1..=n)
        .map(|i| Team {
            id: format!("t{i}"),
            event_id: "ev".into(),
            name: format!("Table {i}"),
            position: i as i64,
            learner_id: Team::learner_id_for(&format!("t{i}")),
            created_at: 0,
        })
        .collect()
}

fn em_event(m: &Module, s: &EventSettings, state: EventState) -> EmEvent {
    EmEvent {
        id: "ev".into(),
        title: "Board".into(),
        module_id: m.id.clone(),
        module_version: m.version.clone(),
        settings: s.clone(),
        state,
        created_by: "fay".into(),
        created_at: 0,
        version: 1,
    }
}

fn log_row(seq: i64, at: i64, kind: LogKind, data: Value) -> LogRow {
    LogRow {
        seq,
        event_id: "ev".into(),
        at,
        actor_user_id: "fay".into(),
        kind,
        team_id: None,
        user_id: None,
        data,
    }
}

fn running_log() -> Vec<LogRow> {
    vec![
        log_row(
            1,
            0,
            LogKind::Transition,
            json!({"from": "draft", "to": "lobby"}),
        ),
        log_row(
            2,
            RUNNING,
            LogKind::Transition,
            json!({"from": "lobby", "to": "running"}),
        ),
    ]
}

/// Each table's events, with a progress `seq` per event.
struct Script<'a> {
    m: &'a Module,
    seq: i64,
    events: HashMap<TeamId, Vec<(i64, Event)>>,
}

impl<'a> Script<'a> {
    fn new(m: &'a Module) -> Self {
        Script {
            m,
            seq: 0,
            events: HashMap::new(),
        }
    }

    fn attempt(&mut self, team: &str, key: &str, at: i64, passed: bool) {
        self.seq += 1;
        let l = self.m.lesson(key).unwrap();
        let e = Event {
            event_id: format!("e{}", self.seq),
            learner_id: Team::learner_id_for(team),
            device_id: SERVER.into(),
            module_id: self.m.id.clone(),
            module_version: self.m.version.clone(),
            lesson_id: self.m.lesson_id(l),
            kind: EventKind::Attempt,
            detail: json!({"passed": passed, "right": u8::from(passed), "of": 1,
                           "optional_met": 0, "blank": false}),
            at,
        };
        self.events
            .entry(team.to_string())
            .or_default()
            .push((self.seq, e));
    }
}

fn source<'a>(
    ev: &'a EmEvent,
    m: &'a Module,
    n: usize,
    script: &Script<'_>,
    log: Vec<LogRow>,
) -> Source<'a> {
    Source {
        event: ev,
        module: Ok(m),
        teams: teams(n),
        roster: Vec::new(),
        names: HashMap::new(),
        events: script.events.clone(),
        log,
        final_board: None,
        read_skipped: 0,
        server_device: SERVER,
        now: RUNNING + 600,
    }
}

fn stamp() -> Stamp {
    Stamp::new(Arc::new(()))
}

/// Builds the whole board of `src` with the real scorer.
fn built(src: Source<'_>) -> Value {
    let cache = BoardCache::new();
    let poll = board::build(
        &cache,
        "ev",
        "1.1",
        &stamp(),
        None,
        || Ok::<_, ()>(src),
        score,
    )
    .unwrap();
    poll.snapshot()
        .board_json(&HashSet::new(), RUNNING + 600)
        .unwrap()
}

fn table<'a>(board: &'a Value, team: &str) -> &'a Value {
    board["tables"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["team_id"] == team)
        .unwrap_or_else(|| panic!("no table {team}: {board}"))
}

fn dot<'a>(board: &'a Value, team: &str, key: &str) -> &'a Value {
    table(board, team)["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["key"] == key)
        .unwrap()
}

#[test]
fn board_reflects_passes_attempts_and_hint_unlocks() {
    let (m, s) = fixture();
    assert_eq!(s.hint_unlock_after, 2);
    let ev = em_event(&m, &s, EventState::Running);
    let mut sc = Script::new(&m);
    sc.attempt("t1", "first", RUNNING + 10, true);
    sc.attempt("t1", "second", RUNNING + 20, false);
    sc.attempt("t1", "second", RUNNING + 30, false);
    sc.attempt("t2", "first", RUNNING + 15, false);
    // Before the event ran: not counted.
    sc.attempt("t2", "second", RUNNING - 5, false);
    let b = built(source(&ev, &m, 2, &sc, running_log()));

    assert_eq!(dot(&b, "t1", "first")["state"], "passed");
    assert_eq!(dot(&b, "t1", "second")["state"], "hint_unlocked");
    assert_eq!(dot(&b, "t1", "finale")["state"], "untouched");
    assert_eq!(dot(&b, "t1", "review")["state"], "untouched");
    assert_eq!(dot(&b, "t2", "first")["state"], "attempted");
    assert_eq!(dot(&b, "t2", "second")["state"], "untouched");
    let keys: Vec<&str> = table(&b, "t1")["lessons"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["first", "second", "finale", "review"]);

    let t1 = table(&b, "t1");
    assert_eq!(t1["current"], "second");
    assert_eq!(t1["wrong_on_current"], 2);
    assert_eq!(t1["last_activity_at"], RUNNING + 30);
    assert_eq!(t1["rank"], 1);
    assert_eq!(t1["total"], 150);
    let t2 = table(&b, "t2");
    assert_eq!(t2["current"], "first");
    assert_eq!(t2["wrong_on_current"], 1);
    // Counts and dots only: no per-goal failures, no "stuck" flag.
    for key in ["failures", "stuck"] {
        assert!(!b.to_string().contains(key), "{key} in {b}");
    }
    assert_eq!(b["bonus_mode"], json!(BonusMode::First));
    assert_eq!(b["header"]["state"], "running");
    assert_eq!(b["header"]["elapsed"], 600);
    assert_eq!(b["header"]["duration_min"], json!(s.duration_min));
}

#[test]
fn board_marks_solve_places() {
    let (m, s) = fixture();
    let ev = em_event(&m, &s, EventState::Running);
    let mut sc = Script::new(&m);
    for (i, t) in ["t3", "t1", "t4", "t2"].iter().enumerate() {
        sc.attempt(t, "first", RUNNING + 10 * (i as i64 + 1), true);
    }
    sc.attempt("t2", "second", RUNNING + 100, true);
    let b = built(source(&ev, &m, 4, &sc, running_log()));
    for (t, place) in [("t3", 1), ("t1", 2), ("t4", 3), ("t2", 4)] {
        assert_eq!(dot(&b, t, "first")["place"], place, "{t}");
    }
    assert_eq!(dot(&b, "t2", "second")["place"], 1);
    assert!(dot(&b, "t1", "second").get("place").is_none());
    let passed = &b["header"]["passed"];
    assert_eq!(
        passed,
        &json!([{"key": "first", "passed": 4}, {"key": "second", "passed": 1},
                {"key": "finale", "passed": 0}, {"key": "review", "passed": 0}])
    );
    // Tables by rank: t2 has two clues.
    assert_eq!(b["tables"][0]["team_id"], "t2");
}

#[test]
fn unchanged_token_short_circuits() {
    let (m, s) = fixture();
    let ev = em_event(&m, &s, EventState::Running);
    let sc = Script::new(&m);
    let cache = BoardCache::new();
    let st = stamp();
    let scored = Cell::new(0);
    let loaded = Cell::new(0);
    let poll = |token: &str, since: Option<&str>, stamp: &Stamp| {
        board::build(
            &cache,
            "ev",
            token,
            stamp,
            since,
            || {
                loaded.set(loaded.get() + 1);
                Ok::<_, ()>(source(&ev, &m, 2, &sc, running_log()))
            },
            |a: &EventSettings,
             b: &Module,
             c: &[Team],
             d: &HashMap<TeamId, Vec<(i64, Event)>>,
             e: &[LogRow],
             f: &str| {
                scored.set(scored.get() + 1);
                score(a, b, c, d, e, f)
            },
        )
        .unwrap()
    };

    assert!(matches!(poll("1.0", None, &st), Poll::Built(_)));
    assert_eq!((scored.get(), loaded.get()), (1, 1));
    // The same token: the cached board, no read, no scoring.
    assert!(matches!(poll("1.0", None, &st), Poll::Cached(_)));
    assert!(matches!(poll("1.0", Some("1.0"), &st), Poll::Unchanged(_)));
    assert!(matches!(poll("1.0", Some("0.9"), &st), Poll::Cached(_)));
    assert_eq!((scored.get(), loaded.get()), (1, 1));
    assert_eq!(cache.builds(), 1);
    // A new token is built and scored once; the old one is gone.
    assert!(matches!(poll("1.1", Some("1.0"), &st), Poll::Built(_)));
    assert!(matches!(poll("1.1", Some("1.1"), &st), Poll::Unchanged(_)));
    assert_eq!((scored.get(), loaded.get()), (2, 2));
    // Another module set (a swap) rebuilds, even at the same token.
    assert!(matches!(poll("1.1", Some("1.1"), &stamp()), Poll::Built(_)));
    assert_eq!((scored.get(), loaded.get()), (3, 3));

    // A final board is never re-scored.
    let frozen = BoardCache::new();
    let poll = board::build(
        &frozen,
        "ev",
        "9.9",
        &st,
        None,
        || {
            let mut src = source(&ev, &m, 2, &sc, running_log());
            src.final_board = Some(Leaderboard {
                bonus_mode: BonusMode::Fastest,
                rows: Vec::new(),
                skipped: 0,
            });
            Ok::<_, ()>(src)
        },
        |_: &EventSettings,
         _: &Module,
         _: &[Team],
         _: &HashMap<TeamId, Vec<(i64, Event)>>,
         _: &[LogRow],
         _: &str|
         -> Leaderboard { panic!("a final board was re-scored") },
    )
    .unwrap();
    let snap = poll.snapshot();
    assert!(snap.from_final);
    assert_eq!(
        snap.leaderboard.as_ref().unwrap().bonus_mode,
        BonusMode::Fastest
    );
}

#[test]
fn unchanged_json_carries_only_the_live_part() {
    let (m, s) = fixture();
    let ev = em_event(&m, &s, EventState::Running);
    let sc = Script::new(&m);
    let cache = BoardCache::new();
    let mut src = source(&ev, &m, 1, &sc, running_log());
    src.roster = vec![Person {
        user_id: "u1".into(),
        display_name: "Ann".into(),
        team_id: Some("t1".into()),
    }];
    let poll = board::build(
        &cache,
        "ev",
        "1.0",
        &stamp(),
        None,
        || Ok::<_, ()>(src),
        score,
    )
    .unwrap();
    let active: HashSet<String> = ["u1".to_string()].into();
    // Ten seconds on, still running: the clock carries on.
    let v = poll.snapshot().unchanged_json(&active, RUNNING + 610);
    assert_eq!(v["unchanged"], true);
    assert_eq!(v["token"], "1.0");
    assert_eq!(v["live"]["elapsed"], 610);
    assert_eq!(
        v["live"]["tables"],
        json!([{"team_id": "t1", "members": [
            {"user_id": "u1", "display_name": "Ann", "active": true}]}])
    );
    assert!(v.get("tables").is_none() && v.get("header").is_none());
}

#[test]
fn presence_counts_recent_polls_and_sweeps() {
    let p = Presence::new();
    p.seen("ev", "ann", 100);
    p.seen("ev", "bob", 100 + ACTIVE_SECS);
    assert_eq!(p.active("ev", 100 + ACTIVE_SECS).len(), 2);
    let later = p.active("ev", 101 + ACTIVE_SECS);
    assert_eq!(later, ["bob".to_string()].into());
    assert!(p.active("other", 100).is_empty());
    // The sweep runs on a poll a minute after the last one.
    p.seen("ev", "carl", 100 + SWEEP_SECS);
    assert_eq!(p.len(), 2, "ann swept, bob and carl kept");
    p.sweep(1_000);
    assert!(p.is_empty());
}

#[test]
fn board_budget_12_tables() {
    let (m, s) = fixture();
    let ev = em_event(&m, &s, EventState::Running);
    let mut sc = Script::new(&m);
    let keys = ["first", "second", "finale"];
    for i in 0..2_000 {
        let team = format!("t{}", i % 12 + 1);
        let key = keys[(i / 12) % 3];
        sc.attempt(&team, key, RUNNING + i as i64, i % 5 == 0);
    }
    let started = Instant::now();
    let b = built(source(&ev, &m, 12, &sc, running_log()));
    let took = started.elapsed();
    eprintln!("board_budget_12_tables: 12 tables, 2,000 events, built in {took:?}");
    assert_eq!(b["tables"].as_array().unwrap().len(), 12);
    assert!(took < Duration::from_secs(1), "built in {took:?}");
}

// ----------------------------------------------------------- route half

async fn board_of(s: &Server, ev: &Ev, since: Option<&str>) -> Value {
    let path = match since {
        Some(t) => format!("/api/facilitator/events/{}/board?since={t}", ev.id),
        None => format!("/api/facilitator/events/{}/board", ev.id),
    };
    let (status, body) = s.fac(Method::GET, &path, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

async fn status_of(s: &Server, cookie: &str) -> Value {
    let (status, body) = s.send(cookie, Method::GET, "/api/event/status", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// A check one second after the last thing that happened.
async fn check(s: &Server, cookie: &str, key: &str, answer: &str) -> Value {
    s.clock.advance(Duration::from_secs(1));
    let (status, body) = s
        .send(
            cookie,
            Method::POST,
            &format!("/api/lessons/events/{key}/check"),
            Some(json!({ "answer": answer })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{key}: {body}");
    body
}

fn builds(s: &Server) -> u64 {
    s.server().boards.builds()
}

fn members_of(board: &Value, team: &str) -> Vec<(String, bool)> {
    let tables = board
        .get("tables")
        .or_else(|| board["live"].get("tables"))
        .unwrap();
    tables
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["team_id"] == team)
        .unwrap()["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["display_name"].as_str().unwrap().to_string(),
                p["active"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn token_moves_on_progress_on_log_and_on_seating() {
    let s = Server::new();
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let a = s.cookie(&ann);
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.add(&ev, json!({"user_ids": [bob.id]})).await;
    s.reach(&ev, "running").await;

    let t0 = board_of(&s, &ev, None).await["token"]
        .as_str()
        .unwrap()
        .to_string();
    let same = board_of(&s, &ev, Some(&t0)).await;
    assert_eq!(same["unchanged"], true, "{same}");
    assert_eq!(same["token"], t0);
    assert!(same.get("tables").is_none() && same.get("header").is_none());

    // Progress under a table.
    check(&s, &a, "first", "nope").await;
    let t1 = board_of(&s, &ev, Some(&t0)).await;
    assert!(t1.get("unchanged").is_none(), "{t1}");
    let t1 = t1["token"].as_str().unwrap().to_string();
    assert_ne!(t1, t0);
    assert_eq!(
        dot_state(&board_of(&s, &ev, None).await, &ev.teams[0], "first"),
        "attempted"
    );

    // A log row (an award).
    let (status, _) = s
        .fac(
            Method::POST,
            &format!("/api/facilitator/events/{}/awards", ev.id),
            Some(json!({"team": ev.teams[1], "points": 50, "label": "<b>Tidy</b> work"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);
    let b2 = board_of(&s, &ev, Some(&t1)).await;
    let t2 = b2["token"].as_str().unwrap().to_string();
    assert_ne!(t2, t1);
    // The ticker carries the label as stored, for the console to set as text.
    let tick = &b2["header"]["ticker"][0];
    assert_eq!(tick["kind"], "award");
    assert_eq!(tick["detail"]["label"], "<b>Tidy</b> work");
    assert_eq!(tick["table"], "Table 2");

    // Seating.
    let (status, body) = s.seat(&ev, &bob, json!(ev.teams[1])).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let b3 = board_of(&s, &ev, Some(&t2)).await;
    assert_ne!(b3["token"], t2);
    assert_eq!(b3["header"]["ticker"][0]["kind"], "member_seated");
    assert_eq!(b3["header"]["ticker"][0]["person"], "bob display");

    // A progress event under someone's own id moves nothing.
    let t3 = b3["token"].as_str().unwrap().to_string();
    let mine = s
        .state
        .store
        .max_seq(std::slice::from_ref(&ann.id))
        .unwrap();
    assert_eq!(mine, None);
    assert_eq!(board_of(&s, &ev, Some(&t3)).await["unchanged"], true);
}

fn dot_state(board: &Value, team: &str, key: &str) -> String {
    dot(board, team, key)["state"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn repeated_polls_score_once() {
    let s = Server::new();
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.seat_at(&ev, &[&bob], 1).await;
    s.reach(&ev, "running").await;
    check(&s, &a, "first", "one").await;
    s.clock.advance(Duration::from_secs(1));
    s.go(&ev, "revealed").await;

    let token = board_of(&s, &ev, None).await["token"]
        .as_str()
        .unwrap()
        .to_string();
    let after_first = builds(&s);
    for _ in 0..5 {
        assert_eq!(board_of(&s, &ev, Some(&token)).await["unchanged"], true);
        board_of(&s, &ev, None).await;
        let st = status_of(&s, &a).await;
        assert_eq!(st["score"], 150);
        status_of(&s, &b).await;
        let (status, _) = s
            .send(&a, Method::GET, "/api/event/leaderboard", None)
            .await;
        assert_eq!(status, StatusCode::OK);
        s.fac(
            Method::GET,
            &format!("/api/facilitator/events/{}/leaderboard", ev.id),
            None,
        )
        .await;
    }
    assert_eq!(builds(&s), after_first, "polls with no change scored again");

    // The close: one build, which keeps the final board; then polls of
    // the closed event read the snapshot, never the log again.
    s.go(&ev, "closed").await;
    let closed = builds(&s);
    assert_eq!(closed, after_first + 1);
    assert!(s.server().events.final_board(&ev.id).unwrap().is_some());
    for _ in 0..5 {
        let st = status_of(&s, &a).await;
        assert_eq!(st["event"]["state"], "closed");
        assert_eq!(st["score"], 150);
        assert_eq!(st["leaderboard_visible"], true);
        board_of(&s, &ev, None).await;
    }
    assert_eq!(builds(&s), closed);
}

#[tokio::test]
async fn new_solve_invalidates_cache() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.reach(&ev, "running").await;

    let before = board_of(&s, &ev, None).await;
    let token = before["token"].as_str().unwrap().to_string();
    assert_eq!(table(&before, &ev.teams[0])["total"], 0);
    let built = builds(&s);
    assert_eq!(check(&s, &a, "first", "one").await["passed"], true);
    let after = board_of(&s, &ev, Some(&token)).await;
    assert_eq!(builds(&s), built + 1);
    assert_eq!(table(&after, &ev.teams[0])["total"], 150);
    assert_eq!(dot_state(&after, &ev.teams[0], "first"), "passed");
    assert_eq!(dot(&after, &ev.teams[0], "first")["place"], 1);
    assert_eq!(
        after["header"]["passed"][0],
        json!({"key": "first", "passed": 1})
    );
}

#[tokio::test]
async fn members_active_counts_recent_polls_only() {
    let s = Server::new();
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let a = s.cookie(&ann);
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann, &bob], 0).await;
    s.reach(&ev, "running").await;

    let b = board_of(&s, &ev, None).await;
    let token = b["token"].as_str().unwrap().to_string();
    let none = vec![
        ("ann display".to_string(), false),
        ("bob display".to_string(), false),
    ];
    assert_eq!(members_of(&b, &ev.teams[0]), none);

    status_of(&s, &a).await;
    let polled = vec![
        ("ann display".to_string(), true),
        ("bob display".to_string(), false),
    ];
    // An unchanged poll still says who is active, and costs no build.
    let built = builds(&s);
    let same = board_of(&s, &ev, Some(&token)).await;
    assert_eq!(same["unchanged"], true);
    assert_eq!(members_of(&same, &ev.teams[0]), polled);
    assert_eq!(builds(&s), built);

    s.clock.advance(Duration::from_secs(ACTIVE_SECS as u64));
    assert_eq!(
        members_of(&board_of(&s, &ev, None).await, &ev.teams[0]),
        polled
    );
    s.clock.advance(Duration::from_secs(1));
    assert_eq!(
        members_of(&board_of(&s, &ev, None).await, &ev.teams[0]),
        none
    );
    // The clock moves on in an unchanged poll too.
    let live = board_of(&s, &ev, Some(&token)).await;
    assert_eq!(live["unchanged"], true);
    assert_eq!(live["live"]["elapsed"], ACTIVE_SECS + 1);
}

#[tokio::test]
async fn unseated_members_listed() {
    let s = Server::new();
    let ann = s.learner("ann");
    let carl = s.learner("carl");
    let dee = s.learner("dee");
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.add(&ev, json!({"user_ids": [carl.id, dee.id]})).await;
    s.go(&ev, "lobby").await;

    let b = board_of(&s, &ev, None).await;
    let unseated = &b["header"]["unseated"];
    assert_eq!(unseated["count"], 2);
    let mut names: Vec<&str> = unseated["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["display_name"].as_str().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["carl display", "dee display"]);
    assert_eq!(
        members_of(&b, &ev.teams[0]),
        vec![("ann display".into(), false)]
    );

    let (status, _) = s.seat(&ev, &carl, json!(ev.teams[1])).await;
    assert_eq!(status, StatusCode::OK);
    let b = board_of(&s, &ev, None).await;
    assert_eq!(b["header"]["unseated"]["count"], 1);
    assert_eq!(
        b["header"]["unseated"]["members"][0]["display_name"],
        "dee display"
    );
}

#[tokio::test]
async fn bonus_mode_shown_in_list_and_status() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let ev = s.event("events", 2, json!({"bonus_mode": "fastest"})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    let (status, list) = s.fac(Method::GET, "/api/facilitator/events", None).await;
    assert_eq!(status, StatusCode::OK);
    let row = list
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == ev.id.as_str())
        .unwrap();
    assert_eq!(row["bonus_mode"], "fastest");

    s.reach(&ev, "running").await;
    // Hidden with the leaderboard until the reveal.
    assert!(status_of(&s, &a).await.get("bonus_mode").is_none());
    s.go(&ev, "revealed").await;
    assert_eq!(status_of(&s, &a).await["bonus_mode"], "fastest");
    s.go(&ev, "closed").await;
    assert_eq!(status_of(&s, &a).await["bonus_mode"], "fastest");
}

// ------------------------------------- cache invalidation, end to end

/// The board after `change`: it was rebuilt (one more build), and a poll
/// with the old token gets the whole board, not "unchanged".
async fn refreshed_by<F: std::future::Future<Output = ()>>(
    s: &Server,
    ev: &Ev,
    what: &str,
    change: F,
) -> Value {
    let before = board_of(s, ev, None).await;
    let token = before["token"].as_str().unwrap().to_string();
    assert_eq!(board_of(s, ev, Some(&token)).await["unchanged"], true);
    let built = builds(s);
    change.await;
    let after = board_of(s, ev, Some(&token)).await;
    assert!(after.get("unchanged").is_none(), "{what}: {after}");
    assert_eq!(builds(s), built + 1, "{what}: one rebuild");
    after
}

/// A seated, running event on the fixture with ann at table 1 and bob at
/// table 2, ann having passed `first`.
async fn busy_event(s: &Server) -> (Ev, User, User) {
    let ann = s.learner("ann");
    let bob = s.learner("bob");
    let ev = s.event("events", 2, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.seat_at(&ev, &[&bob], 1).await;
    s.reach(&ev, "running").await;
    let a = s.cookie(&ann);
    assert_eq!(check(s, &a, "first", "one").await["passed"], true);
    (ev, ann, bob)
}

#[tokio::test]
async fn a_void_refreshes_the_board() {
    let s = Server::new();
    let (ev, ..) = busy_event(&s).await;
    let (status, body) = s
        .fac(
            Method::POST,
            &format!("/api/facilitator/events/{}/awards", ev.id),
            Some(json!({"team": ev.teams[0], "points": 70, "label": "Tidy"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let award = body["award"].as_i64().unwrap();
    let with = table(&board_of(&s, &ev, None).await, &ev.teams[0])["total"].clone();
    let after = refreshed_by(&s, &ev, "void", async {
        let (status, body) = s
            .fac(
                Method::POST,
                &format!("/api/facilitator/events/{}/awards/{award}/void", ev.id),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    })
    .await;
    assert_eq!(with, 220);
    assert_eq!(table(&after, &ev.teams[0])["total"], 150);
    assert_eq!(after["header"]["ticker"][0]["kind"], "void");
}

#[tokio::test]
async fn a_rename_refreshes_the_board() {
    let s = Server::new();
    let (ev, ..) = busy_event(&s).await;
    let after = refreshed_by(&s, &ev, "rename", async {
        let (status, body) = s
            .fac(
                Method::PATCH,
                &format!("/api/facilitator/events/{}/teams/{}", ev.id, ev.teams[1]),
                Some(json!({"name": "The Owls"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    })
    .await;
    assert_eq!(table(&after, &ev.teams[1])["name"], "The Owls");
    // The leaderboard the board scored carries the new name too.
    let (_, lb) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}/leaderboard", ev.id),
            None,
        )
        .await;
    assert!(lb["rows"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["name"] == "The Owls"));
}

#[tokio::test]
async fn a_member_move_refreshes_the_board() {
    let s = Server::new();
    let (ev, _, bob) = busy_event(&s).await;
    let after = refreshed_by(&s, &ev, "move", async {
        let (status, body) = s.seat(&ev, &bob, json!(ev.teams[0])).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    })
    .await;
    let mut names: Vec<String> = members_of(&after, &ev.teams[0])
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    names.sort();
    assert_eq!(names, ["ann display", "bob display"]);
    assert!(members_of(&after, &ev.teams[1]).is_empty());
}

#[tokio::test]
async fn a_module_reload_refreshes_the_board() {
    let s = Server::new();
    let (ev, ..) = busy_event(&s).await;
    let reload = |m: Module| {
        s.state
            .modules
            .swap(vec![events::module("modules/case-0"), m], Vec::new())
    };
    // The same version, loaded again: a rebuild, the same board.
    let before = board_of(&s, &ev, None).await;
    let after = refreshed_by(&s, &ev, "reload", async {
        reload(events::module("tests/fixtures_events/events"))
    })
    .await;
    assert_eq!(after["tables"], before["tables"]);
    // Another version: the board can't be drawn, and says why.
    let mut other = events::module("tests/fixtures_events/events");
    other.version = "9.9.9".into();
    let token = after["token"].as_str().unwrap().to_string();
    reload(other);
    let (status, body) = s
        .fac(
            Method::GET,
            &format!("/api/facilitator/events/{}/board?since={token}", ev.id),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert!(
        body["error"].as_str().unwrap().contains("another version"),
        "{body}"
    );
}

/// A closed event whose final board couldn't be kept at the close keeps
/// it on a later read, though no token moved (Task 7 review M1).
#[tokio::test]
async fn a_failed_final_board_keep_is_retried_on_every_read() {
    let s = Server::new();
    let (ev, ann, _) = busy_event(&s).await;
    let a = s.cookie(&ann);
    s.clock.advance(Duration::from_secs(1));
    s.go(&ev, "revealed").await;
    // Every insert of a final board fails until the trigger goes.
    let db = rusqlite::Connection::open(s.server().config.data_dir.join("progress.db")).unwrap();
    db.execute_batch(
        "CREATE TRIGGER no_keep BEFORE INSERT ON em_final_boards \
         BEGIN SELECT RAISE(ABORT, 'disk on fire'); END;",
    )
    .unwrap();
    s.go(&ev, "closed").await;
    let failed = || {
        s.log
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.contains("the final board wasn't kept"))
            .count()
    };
    assert_eq!(failed(), 1, "the close tried once");
    assert!(s.server().events.final_board(&ev.id).unwrap().is_none());
    let built = builds(&s);
    // Reads of the cached snapshot each try again, without rescoring.
    for n in 2..=3 {
        assert_eq!(status_of(&s, &a).await["score"], 150);
        assert_eq!(failed(), n);
    }
    db.execute_batch("DROP TRIGGER no_keep;").unwrap();
    let st = status_of(&s, &a).await;
    assert_eq!(st["score"], 150);
    let kept = s.server().events.final_board(&ev.id).unwrap();
    assert_eq!(kept.expect("kept on this read").rows[0].total, 150);
    // Once kept, reads don't try again: a keep now would fail and log.
    db.execute_batch(
        "CREATE TRIGGER no_keep BEFORE INSERT ON em_final_boards \
         BEGIN SELECT RAISE(ABORT, 'disk on fire'); END;",
    )
    .unwrap();
    board_of(&s, &ev, None).await;
    status_of(&s, &a).await;
    assert_eq!(failed(), 3);
    assert_eq!(builds(&s), built, "no read rescored");
}
