//! The event gate (Plan 2d Task 4): the state rules (lobby, pause, the
//! gated reveal), Show answer off for members, hints unlocked by wrong
//! answers, the check's hint text withheld until then, count-only
//! accusation feedback, server-stamped event times, and Python lessons
//! refused at request time (P4, P6, P9, P19–P22).
//!
//! The case modules are read in place, never changed. Answers, hint texts
//! and the reveal's wording come from the module files at test time, so no
//! case text is written here.

#[cfg(feature = "sandbox")]
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use axum::http::{Method, StatusCode};
use serde_json::{json, Value};
use trainer::check::CheckSpec;
#[cfg(feature = "sandbox")]
use trainer::module::load_module;
use trainer::module::{learner_sections, Lesson, Module};
use trainer::progress::{Event, EventKind};
use trainer::web::roles::LEARNER_MUTATIONS;

const LOBBY: &str = "The facilitator hasn't started yet";
const GATED: &str = "The facilitator opens this at the end";
const PAUSED: &str = "Paused by the facilitator";
const CASE_CLOSED: &str = "The case is closed";
const SOLUTION_OFF: &str = "Show answer is off during events";
#[cfg(feature = "sandbox")]
const EVENT_PYTHON_REASON: &str =
    "runs your Python inside its check, which events can't score fairly yet";

/// Every message the gate refuses with, so "allowed" can mean "not one of
/// these".
const GATE_MESSAGES: [&str; 5] = [LOBBY, GATED, PAUSED, CASE_CLOSED, SOLUTION_OFF];

/// A play lesson (an `answer` check) and the accusation (`answers`).
const CLUE: &str = "fresh-but-frozen-no-sql";
const ACCUSATION: &str = "accusation-no-sql";
/// The gated lesson (`answers`).
const GATED_KEY: &str = "five-decisions";

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;
#[cfg(feature = "sandbox")]
use events::repo;
#[cfg(feature = "sandbox")]
use events::shared_sandbox;
use events::{kinds, module, send, Server};

fn case0() -> Module {
    module("modules/case-0")
}

fn lesson_of<'a>(m: &'a Module, key: &str) -> &'a Lesson {
    m.lesson(key).unwrap_or_else(|| panic!("no lesson {key}"))
}

/// The shipped solution of a lesson, as the learner would type it.
fn solution(m: &Module, key: &str, file: &str) -> String {
    let l = lesson_of(m, key);
    std::fs::read_to_string(
        m.root
            .join("solutions")
            .join(&l.chapter_dir)
            .join(&l.lesson_dir)
            .join(file),
    )
    .unwrap()
    .trim()
    .to_string()
}

/// The shipped answers of an `answers` lesson.
fn solution_answers(m: &Module, key: &str) -> Vec<String> {
    trainer::check::answer::parse_answers_file(&solution(m, key, "answers.toml")).unwrap()
}

/// The longest run of plain words (letters and digits only, at most six)
/// in `text`: it reads the same in markdown, HTML and JSON.
fn plain_words(text: &str) -> String {
    let mut best: Vec<&str> = Vec::new();
    let mut run: Vec<&str> = Vec::new();
    for w in text.split_whitespace() {
        if w.chars().all(|c| c.is_ascii_alphanumeric()) {
            run.push(w);
            if run.len() > best.len() {
                best = run.clone();
            }
        } else {
            run.clear();
        }
    }
    assert!(best.len() >= 3, "no plain words in {text:?}");
    best.truncate(6);
    best.join(" ")
}

/// Plain words from the lesson's `## Hint` section.
fn hint_line(m: &Module, key: &str) -> String {
    let (_, hint) = learner_sections(&lesson_of(m, key).body_md);
    plain_words(&hint.expect("the lesson has a hint"))
}

/// The `hint` text of an `answer` check, or of each `answers` box.
fn check_hints(m: &Module, key: &str) -> Vec<String> {
    match &lesson_of(m, key).check {
        CheckSpec::Answer { hint, .. } => hint.iter().cloned().collect(),
        CheckSpec::Answers { items } => items.iter().filter_map(|i| i.hint.clone()).collect(),
        other => panic!("not an answer check: {other:?}"),
    }
}

fn lesson_path(module: &str, key: &str) -> String {
    format!("/api/lessons/{module}/{key}")
}

async fn check_answer(s: &Server, cookie: &str, key: &str, answer: &str) -> (StatusCode, Value) {
    s.send(
        cookie,
        Method::POST,
        &format!("{}/check", lesson_path("case-0", key)),
        Some(json!({ "answer": answer })),
    )
    .await
}

async fn check_answers(
    s: &Server,
    cookie: &str,
    key: &str,
    answers: &[String],
) -> (StatusCode, Value) {
    s.send(
        cookie,
        Method::POST,
        &format!("{}/check", lesson_path("case-0", key)),
        Some(json!({ "answers": answers })),
    )
    .await
}

async fn open_hint(s: &Server, cookie: &str, key: &str) -> (StatusCode, Value) {
    s.send(
        cookie,
        Method::POST,
        &format!("{}/hint", lesson_path("case-0", key)),
        None,
    )
    .await
}

// ------------------------------------------------------------ gate table

/// One acting request on a lesson, as a member's page would send it.
struct Req {
    method: Method,
    path: String,
    body: Option<Value>,
    /// The inventory row it drives, or `None` for the lesson GET.
    row: &'static str,
}

/// Every lesson action a member can send on `key`: the `/api/lessons/`
/// rows of `LEARNER_MUTATIONS` (P21) plus the GET file and answers routes.
/// A lesson route added to the inventory fails here until it is driven.
fn acting_requests(key: &str, answers_lesson: bool) -> Vec<Req> {
    let base = lesson_path("case-0", key);
    let file = if answers_lesson {
        "answers.toml"
    } else {
        "answer.txt"
    };
    let check_body = if answers_lesson {
        json!({"answers": ["x"]})
    } else {
        json!({"answer": "x"})
    };
    let mut out = vec![
        Req {
            method: Method::GET,
            path: format!("{base}/files/{file}"),
            body: None,
            row: "GET /api/lessons/{id}/{key}/files/{*name}",
        },
        Req {
            method: Method::GET,
            path: format!("{base}/answers"),
            body: None,
            row: "GET /api/lessons/{id}/{key}/answers",
        },
    ];
    for (method, pattern) in LEARNER_MUTATIONS
        .iter()
        .filter(|(_, p)| p.starts_with("/api/lessons/"))
    {
        let rest = pattern
            .strip_prefix("/api/lessons/{id}/{key}")
            .unwrap_or_else(|| panic!("an unexpected lesson route {pattern}"));
        let (path, body) = match (method.as_str(), rest) {
            ("PUT", "/files/{*name}") => (
                format!("{base}/files/{file}"),
                Some(json!({"content": "x"})),
            ),
            ("DELETE", "/files/{*name}") => (format!("{base}/files/{file}.conflict"), None),
            ("POST", "/check") => (format!("{base}/check"), Some(check_body.clone())),
            ("PUT", "/answers") => (format!("{base}/answers"), Some(json!({"answers": ["x"]}))),
            // Gated as a Check; past the gate, 404 on a lesson that isn't a story.
            ("POST", "/story") => (format!("{base}/story"), Some(json!({"path": []}))),
            ("POST", "/hint" | "/reset" | "/run" | "/solution" | "/preview-check" | "/tool") => {
                (format!("{base}{rest}"), None)
            }
            _ => panic!("a lesson route the gate table doesn't drive yet: {method} {pattern}"),
        };
        let row: &'static str = Box::leak(format!("{method} {pattern}").into_boxed_str());
        out.push(Req {
            method: method.clone(),
            path,
            body,
            row,
        });
    }
    out
}

/// What the gate does to a request in one cell of the table.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Want {
    /// Not refused by the gate (the route's own answer stands).
    Allowed,
    Refused(StatusCode, &'static str),
}

/// Drives every acting request on `key` as `cookie` and checks each
/// against `want(row)`. Refused requests record nothing for the table.
async fn drive(
    s: &Server,
    cookie: &str,
    team: &str,
    key: &str,
    answers_lesson: bool,
    want: impl Fn(&str) -> Want,
) {
    for r in acting_requests(key, answers_lesson) {
        let before = s.events_by_id(team).len();
        let (status, body) = s.send(cookie, r.method.clone(), &r.path, r.body).await;
        let msg = body["error"].as_str().unwrap_or("");
        // Preview never runs on the server: 409 for everyone, ungated.
        if r.row.ends_with("/preview-check") {
            assert_eq!(status, StatusCode::CONFLICT, "{}: {body}", r.row);
            continue;
        }
        // A tool's direct run is the local app's alone: no such route here.
        if r.row.ends_with("/tool") {
            assert_eq!(status, StatusCode::NOT_FOUND, "{}: {body}", r.row);
            continue;
        }
        match want(r.row) {
            Want::Allowed => {
                assert!(
                    status != StatusCode::LOCKED && !GATE_MESSAGES.contains(&msg),
                    "{key} {}: refused by the gate: {status} {body}",
                    r.row
                );
            }
            Want::Refused(code, text) => {
                assert_eq!(status, code, "{key} {}: {body}", r.row);
                assert_eq!(msg, text, "{key} {}", r.row);
                assert_eq!(
                    s.events_by_id(team).len(),
                    before,
                    "{key} {}: a refused request recorded something",
                    r.row
                );
            }
        }
    }
}

/// The keys of a locked lesson card: nothing of the lesson but its title.
fn assert_locked_card(body: &Value, key: &str, reason: &str) {
    let mut keys: Vec<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort();
    assert_eq!(keys, ["key", "locked", "reason", "title"], "{body}");
    assert_eq!(body["key"], key);
    assert_eq!(body["locked"], true);
    assert_eq!(body["reason"], reason);
}

async fn lesson_get(s: &Server, cookie: &str, key: &str) -> (StatusCode, Value) {
    s.send(cookie, Method::GET, &lesson_path("case-0", key), None)
        .await
}

/// The gate table's play column in `state`, on a clue and the accusation.
async fn play_column(state: &str, card: Option<&'static str>, refuse: Option<&'static str>) {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(&[&sam], json!({"hint_unlock_after": 0}), state)
        .await;
    let team = ev.team_learner(0);
    for (key, answers) in [(CLUE, false), (ACCUSATION, true)] {
        let (status, body) = lesson_get(&s, &c, key).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        match card {
            Some(reason) => assert_locked_card(&body, key, reason),
            None => assert!(body["html"].is_string(), "{state} {key}: {body}"),
        }
        drive(&s, &c, &team, key, answers, |row| {
            if row.ends_with("/solution") {
                return Want::Refused(StatusCode::FORBIDDEN, SOLUTION_OFF);
            }
            match (card, refuse) {
                (Some(reason), _) => Want::Refused(StatusCode::LOCKED, reason),
                (None, Some(reason)) if !row.starts_with("GET ") => {
                    Want::Refused(StatusCode::LOCKED, reason)
                }
                _ => Want::Allowed,
            }
        })
        .await;
    }
}

/// The gate table's gated column in `state`.
async fn gated_column(state: &str, open: bool) {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(&[&sam], json!({"hint_unlock_after": 0}), state)
        .await;
    let team = ev.team_learner(0);
    let (status, body) = lesson_get(&s, &c, GATED_KEY).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    if open {
        assert!(body["html"].is_string(), "{body}");
    } else {
        assert_locked_card(&body, GATED_KEY, GATED);
    }
    drive(&s, &c, &team, GATED_KEY, true, |row| {
        if row.ends_with("/solution") {
            Want::Refused(StatusCode::FORBIDDEN, SOLUTION_OFF)
        } else if open {
            Want::Allowed
        } else {
            Want::Refused(StatusCode::LOCKED, GATED)
        }
    })
    .await;
}

#[tokio::test]
async fn gate_table_lobby_play() {
    play_column("lobby", Some(LOBBY), None).await;
}

#[tokio::test]
async fn gate_table_lobby_gated() {
    gated_column("lobby", false).await;
}

#[tokio::test]
async fn gate_table_running_play() {
    play_column("running", None, None).await;
}

#[tokio::test]
async fn gate_table_running_gated() {
    gated_column("running", false).await;
}

#[tokio::test]
async fn gate_table_paused_play() {
    play_column("paused", None, Some(PAUSED)).await;
}

#[tokio::test]
async fn gate_table_paused_gated() {
    gated_column("paused", false).await;
}

#[tokio::test]
async fn gate_table_revealed_play() {
    play_column("revealed", None, Some(CASE_CLOSED)).await;
}

#[tokio::test]
async fn gate_table_revealed_gated() {
    gated_column("revealed", true).await;
}

/// After `closed` the member is back to their own progress: nothing is
/// gated, Show answer works and the hint is in the lesson JSON again.
#[tokio::test]
async fn gate_table_closed_both_columns() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s.case_event(&[&sam], json!({}), "closed").await;
    let team = ev.team_learner(0);
    for (key, answers) in [(CLUE, false), (ACCUSATION, true), (GATED_KEY, true)] {
        let (status, body) = lesson_get(&s, &c, key).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body["hint_html"].is_string(), "{key}: {body}");
        drive(&s, &c, &team, key, answers, |_| Want::Allowed).await;
        let (status, _) = s
            .send(
                &c,
                Method::POST,
                &format!("{}/solution", lesson_path("case-0", key)),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{key}");
    }
    assert!(s.events_by_id(&team).is_empty(), "nothing for the table");
    assert!(!s.events_by_id(&sam.id).is_empty(), "practice is theirs");
}

#[tokio::test]
async fn paused_event_refuses_every_acting_route() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let m = case0();
    let ev = s
        .case_event(&[&ann, &bob], json!({"hint_unlock_after": 0}), "running")
        .await;
    let team = ev.team_learner(0);
    // A draft saved while running stays as it was.
    let file = format!("{}/files/answer.txt", lesson_path("case-0", CLUE));
    let (status, _) = s
        .send(&a, Method::PUT, &file, Some(json!({"content": "draft"})))
        .await;
    assert_eq!(status, StatusCode::OK);
    s.go(&ev, "paused").await;
    let before = s.events_by_id(&team).len();

    // A check submitted during the pause is refused and records nothing,
    // even with the right answer.
    let right = solution(&m, CLUE, "answer.txt");
    let (status, body) = check_answer(&s, &b, CLUE, &right).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(body["error"], PAUSED);
    for (key, answers) in [(CLUE, false), (ACCUSATION, true)] {
        drive(&s, &b, &team, key, answers, |row| {
            if row.ends_with("/solution") {
                Want::Refused(StatusCode::FORBIDDEN, SOLUTION_OFF)
            } else if row.starts_with("GET ") {
                Want::Allowed
            } else {
                Want::Refused(StatusCode::LOCKED, PAUSED)
            }
        })
        .await;
    }
    assert_eq!(s.events_by_id(&team).len(), before);
    let (_, got) = s.send(&a, Method::GET, &file, None).await;
    assert_eq!(got["content"], "draft", "the pause changed no draft");

    // Running again, the same check counts.
    s.go(&ev, "running").await;
    let (status, body) = check_answer(&s, &b, CLUE, &right).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], true, "{body}");
}

#[tokio::test]
async fn gated_lesson_withheld_until_reveal() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let m = case0();
    let ev = s.case_event(&[&sam], json!({}), "running").await;
    let team = ev.team_learner(0);
    let base = lesson_path("case-0", GATED_KEY);
    let right = solution_answers(&m, GATED_KEY);

    let (status, body) = lesson_get(&s, &c, GATED_KEY).await;
    assert_eq!(status, StatusCode::OK);
    assert_locked_card(&body, GATED_KEY, GATED);
    for (method, route, body, code) in [
        (
            Method::POST,
            "check",
            Some(json!({ "answers": right })),
            StatusCode::LOCKED,
        ),
        (Method::POST, "hint", None, StatusCode::LOCKED),
        (Method::GET, "answers", None, StatusCode::LOCKED),
        (
            Method::PUT,
            "answers",
            Some(json!({"answers": ["x"]})),
            StatusCode::LOCKED,
        ),
        (Method::GET, "files/answers.toml", None, StatusCode::LOCKED),
        (Method::POST, "solution", None, StatusCode::FORBIDDEN),
    ] {
        let (status, b) = s
            .send(&c, method.clone(), &format!("{base}/{route}"), body)
            .await;
        assert_eq!(status, code, "{method} {route}: {b}");
    }
    // The module view lists it, locked, by title only.
    let (_, md) = s.send(&c, Method::GET, "/api/modules/case-0", None).await;
    let row = md["chapters"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|ch| ch["lessons"].as_array().unwrap().clone())
        .find(|l| l["key"] == GATED_KEY)
        .unwrap();
    assert_eq!(row["locked"], true, "{row}");
    assert!(s.events_by_id(&team).is_empty());

    s.go(&ev, "revealed").await;
    let (status, body) = lesson_get(&s, &c, GATED_KEY).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["html"].is_string(), "{body}");
    assert_eq!(body.get("locked"), None, "{body}");
    let (status, body) = check_answers(&s, &c, GATED_KEY, &right).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], true, "{body}");
    assert_eq!(
        kinds(&s.events_by_id(&team), GATED_KEY),
        [EventKind::Attempt, EventKind::Passed]
    );
}

/// A sentence of the gated lesson's `## The reveal` section, read from the
/// module at test time: plain words, so it reads the same in JSON and HTML.
fn reveal_probe(m: &Module) -> String {
    let body = &lesson_of(m, GATED_KEY).body_md;
    let start = body.find("## The reveal").expect("a reveal section");
    let section = &body[start + "## The reveal".len()..];
    let section = &section[..section.find("\n## ").unwrap_or(section.len())];
    plain_words(section)
}

#[tokio::test]
async fn no_member_response_contains_reveal_text() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let m = case0();
    let probe = reveal_probe(&m);
    let ev = s.case_event(&[&sam], json!({}), "lobby").await;
    let mut gets: Vec<String> = [
        "/api/modules",
        "/api/modules/case-0",
        "/api/event/status",
        "/api/event/leaderboard",
        "/api/prefs",
        "/api/me",
        "/api/progress",
        "/api/learner",
    ]
    .iter()
    .map(|p| p.to_string())
    .collect();
    for l in m.lessons() {
        let base = lesson_path("case-0", &l.key);
        gets.push(base.clone());
        gets.push(format!("{base}/answers"));
        gets.push(format!("{base}/files/answers.toml"));
        gets.push(format!("{base}/files/answer.txt"));
    }
    for state in ["lobby", "running", "paused"] {
        if state != "lobby" {
            s.go(
                &ev,
                if state == "running" {
                    "running"
                } else {
                    "paused"
                },
            )
            .await;
        }
        for path in &gets {
            let (_, body) = s.send(&c, Method::GET, path, None).await;
            assert!(
                !body.to_string().contains(&probe),
                "{state} {path} shows the reveal"
            );
        }
    }
    // The probe is real: the reveal shows it.
    s.go(&ev, "revealed").await;
    let (_, body) = lesson_get(&s, &c, GATED_KEY).await;
    assert!(body.to_string().contains(&probe), "{probe:?} not in {body}");
}

/// Whether any string in `v` contains `needle`.
fn any_string_contains(v: &Value, needle: &str) -> bool {
    match v {
        Value::String(s) => s.contains(needle),
        Value::Array(a) => a.iter().any(|x| any_string_contains(x, needle)),
        Value::Object(o) => o.values().any(|x| any_string_contains(x, needle)),
        _ => false,
    }
}

#[tokio::test]
async fn member_lesson_json_has_no_hint() {
    let s = Server::new();
    let (sam, out) = (s.learner("sam"), s.learner("out"));
    let (c, o) = (s.cookie(&sam), s.cookie(&out));
    let m = case0();
    let ev = s.case_event(&[&sam], json!({}), "lobby").await;
    let mut seen_open = 0;
    for state in ["lobby", "running", "paused", "revealed"] {
        match state {
            "running" => s.go(&ev, "running").await,
            "paused" => s.go(&ev, "paused").await,
            "revealed" => s.go(&ev, "revealed").await,
            _ => {}
        }
        for l in m.lessons() {
            let (status, body) = lesson_get(&s, &c, &l.key).await;
            if status != StatusCode::OK {
                continue;
            }
            assert_eq!(body.get("hint_html"), None, "{state} {}: {body}", l.key);
            if let Some(md) = learner_sections(&l.body_md).1 {
                // The hint as markdown, and as a non-member's page gets it.
                let (_, theirs) = lesson_get(&s, &o, &l.key).await;
                let html = theirs["hint_html"].as_str().unwrap().trim().to_string();
                for text in [md.trim().to_string(), html] {
                    assert!(
                        !any_string_contains(&body, &text),
                        "{state} {}: the hint is in the lesson JSON",
                        l.key
                    );
                }
            }
            if body.get("locked").is_none() {
                seen_open += 1;
                let h = &body["hint"];
                for k in ["exists", "unlocked", "wrong", "unlocks_after"] {
                    assert!(h.get(k).is_some(), "{state} {}: {h}", l.key);
                }
            }
        }
    }
    assert!(seen_open > 10, "only {seen_open} open lessons seen");
}

// ------------------------------------------------------------------ hints

#[tokio::test]
async fn hint_locked_until_n_wrong_answers() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let m = case0();
    let ev = s
        .case_event(&[&ann, &bob], json!({"hint_unlock_after": 2}), "running")
        .await;
    let team = ev.team_learner(0);
    let line = hint_line(&m, CLUE);

    let (_, body) = check_answer(&s, &a, CLUE, "nope").await;
    assert_eq!(body["passed"], false, "{body}");
    let (status, body) = open_hint(&s, &b, CLUE).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(
        body["error"],
        "The hint opens after 2 wrong answers (1 so far)"
    );
    let (_, l) = lesson_get(&s, &b, CLUE).await;
    assert_eq!(
        l["hint"],
        json!({"exists": true, "unlocked": false, "wrong": 1, "unlocks_after": 2})
    );

    let (_, body) = check_answer(&s, &b, CLUE, "still nope").await;
    assert_eq!(body["passed"], false, "{body}");
    let (_, l) = lesson_get(&s, &a, CLUE).await;
    assert_eq!(
        l["hint"],
        json!({"exists": true, "unlocked": true, "wrong": 2, "unlocks_after": 2})
    );
    let (status, body) = open_hint(&s, &a, CLUE).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["hint_html"].as_str().unwrap().contains(&line),
        "{body}"
    );
    // Opening it again shows it again, and records no second `hinted`.
    let (status, again) = open_hint(&s, &b, CLUE).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again, body);
    let hinted = kinds(&s.events_by_id(&team), CLUE)
        .into_iter()
        .filter(|k| *k == EventKind::Hinted)
        .count();
    assert_eq!(hinted, 1);

    // With N = 0 it opens at once.
    let s = Server::new();
    let kim = s.learner("kim");
    let k = s.cookie(&kim);
    s.case_event(&[&kim], json!({"hint_unlock_after": 0}), "running")
        .await;
    let (status, body) = open_hint(&s, &k, CLUE).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["hint_html"].as_str().unwrap().contains(&line));
}

#[tokio::test]
async fn blank_attempts_do_not_unlock_hint() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(&[&sam], json!({"hint_unlock_after": 1}), "running")
        .await;
    let team = ev.team_learner(0);
    // A blank answer box, twice.
    for blank in ["", "   "] {
        let (status, body) = check_answer(&s, &c, CLUE, blank).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["passed"], false);
    }
    // Blank answers boxes on the accusation.
    let (_, body) = check_answers(&s, &c, ACCUSATION, &["".into(), " ".into()]).await;
    assert_eq!(body["passed"], false, "{body}");
    for key in [CLUE, ACCUSATION] {
        let (status, body) = open_hint(&s, &c, key).await;
        assert_eq!(status, StatusCode::LOCKED, "{key}: {body}");
        assert_eq!(
            body["error"],
            "The hint opens after 1 wrong answer (0 so far)"
        );
    }
    let attempts: Vec<Event> = s
        .events_by_id(&team)
        .into_iter()
        .filter(|e| e.kind == EventKind::Attempt)
        .collect();
    assert_eq!(attempts.len(), 3);
    assert!(
        attempts.iter().all(|e| e.detail["blank"] == true),
        "{attempts:?}"
    );
    // One typed wrong answer unlocks it.
    let (_, body) = check_answer(&s, &c, CLUE, "nope").await;
    assert_eq!(body["passed"], false);
    let (status, _) = open_hint(&s, &c, CLUE).await;
    assert_eq!(status, StatusCode::OK);
}

/// An editor lesson's untouched starter is a blank attempt too (P20).
#[cfg(feature = "sandbox")]
#[tokio::test]
async fn blank_editor_attempt_does_not_unlock_hint() {
    let s = Server::with_modules(vec![case0()], |st| st.sandbox = Some(shared_sandbox()));
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(
            &[&sam],
            json!({"play_chapters": ["01-the-case"], "hint_unlock_after": 1}),
            "running",
        )
        .await;
    let team = ev.team_learner(0);
    let key = "upstream";
    let (status, body) = s
        .send(
            &c,
            Method::POST,
            &format!("{}/check", lesson_path("case-0", key)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], false, "{body}");
    let (status, body) = open_hint(&s, &c, key).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    let attempt = s
        .events_by_id(&team)
        .into_iter()
        .find(|e| e.kind == EventKind::Attempt)
        .unwrap();
    assert_eq!(attempt.detail["blank"], true, "{attempt:?}");

    // An edited file isn't blank.
    let (status, _) = s
        .send(
            &c,
            Method::PUT,
            &format!("{}/files/query.sql", lesson_path("case-0", key)),
            Some(json!({"content": "SELECT 1;"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, body) = s
        .send(
            &c,
            Method::POST,
            &format!("{}/check", lesson_path("case-0", key)),
            None,
        )
        .await;
    assert_eq!(body["passed"], false, "{body}");
    let (status, _) = open_hint(&s, &c, key).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn check_hint_text_withheld_until_unlocked() {
    let s = Server::new();
    let (sam, out) = (s.learner("sam"), s.learner("out"));
    let (c, o) = (s.cookie(&sam), s.cookie(&out));
    let m = case0();
    s.case_event(&[&sam], json!({"hint_unlock_after": 2}), "running")
        .await;
    let hint = check_hints(&m, CLUE).remove(0);

    let (_, first) = check_answer(&s, &c, CLUE, "nope").await;
    assert_eq!(first["passed"], false);
    assert!(!first.to_string().contains(&hint), "{first}");
    assert!(
        first["failures"][0].as_str().unwrap().contains("nope"),
        "the rest of the message stays: {first}"
    );
    check_answer(&s, &c, CLUE, "nope again").await;
    let (_, third) = check_answer(&s, &c, CLUE, "and again").await;
    assert!(third.to_string().contains(&hint), "unlocked: {third}");

    // Practice, outside the event: from the first wrong answer, as today.
    let (_, practice) = check_answer(&s, &o, CLUE, "nope").await;
    assert!(practice.to_string().contains(&hint), "{practice}");
}

/// An `answers` lesson's per-box hint texts are withheld the same way: the
/// gated lesson after the reveal.
#[tokio::test]
async fn answers_box_hint_text_withheld_until_unlocked() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let m = case0();
    s.case_event(&[&sam], json!({"hint_unlock_after": 1}), "revealed")
        .await;
    let hints = check_hints(&m, GATED_KEY);
    let mut wrong = solution_answers(&m, GATED_KEY);
    wrong[0] = "zzz".into();
    // The first wrong answer unlocks the hint (N = 1), so this one shows it.
    let (_, first) = check_answers(&s, &c, GATED_KEY, &wrong).await;
    assert_eq!(first["passed"], false, "{first}");
    assert!(hints.iter().any(|h| first.to_string().contains(h.as_str())));

    let s = Server::new();
    let kim = s.learner("kim");
    let k = s.cookie(&kim);
    s.case_event(&[&kim], json!({"hint_unlock_after": 2}), "revealed")
        .await;
    let (_, first) = check_answers(&s, &k, GATED_KEY, &wrong).await;
    assert_eq!(first["passed"], false, "{first}");
    for h in &hints {
        assert!(!first.to_string().contains(h.as_str()), "{first}");
    }
    assert!(
        first["criteria"][0]["failures"][0]
            .as_str()
            .unwrap()
            .contains("zzz"),
        "{first}"
    );
}

#[tokio::test]
async fn wrong_answers_from_another_table_do_not_count() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let (a, b) = (s.cookie(&ann), s.cookie(&bob));
    let ev = s.event("case-0", 2, json!({"hint_unlock_after": 1})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.seat_at(&ev, &[&bob], 1).await;
    s.reach(&ev, "running").await;
    let (_, body) = check_answer(&s, &b, CLUE, "nope").await;
    assert_eq!(body["passed"], false);
    let (status, body) = open_hint(&s, &a, CLUE).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(
        body["error"],
        "The hint opens after 1 wrong answer (0 so far)"
    );
    let (_, l) = lesson_get(&s, &a, CLUE).await;
    assert_eq!(l["hint"]["wrong"], 0, "{l}");
    let (status, _) = open_hint(&s, &b, CLUE).await;
    assert_eq!(status, StatusCode::OK);
}

/// Wrong answers count only inside the lesson's scoring window: a gated
/// lesson's from the reveal, never a play lesson's from practice.
#[tokio::test]
async fn wrong_answers_outside_the_window_do_not_count() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s.event("case-0", 1, json!({"hint_unlock_after": 1})).await;
    s.seat_at(&ev, &[&sam], 0).await;
    // A wrong answer written under the table before the event ran (as an
    // older binary or a restore might leave one) doesn't count.
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "case-0").unwrap();
    let stale = Event {
        event_id: "stale".into(),
        learner_id: ev.team_learner(0),
        device_id: s.state.device_id.clone(),
        module_id: m.id.clone(),
        module_version: m.version.clone(),
        lesson_id: m.lesson_id(lesson_of(m, CLUE)),
        kind: EventKind::Attempt,
        detail: json!({"passed": false, "failures": [], "blank": false}),
        at: 0,
    };
    s.state.store.append(&stale).unwrap();
    s.reach(&ev, "running").await;
    let (status, _) = open_hint(&s, &c, CLUE).await;
    assert_eq!(status, StatusCode::LOCKED);
}

// -------------------------------------------------- show answer, feedback

#[tokio::test]
async fn member_solution_refused() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s.case_event(&[&sam], json!({}), "running").await;
    for state in ["running", "revealed"] {
        if state == "revealed" {
            s.go(&ev, "revealed").await;
        }
        for key in [CLUE, ACCUSATION, GATED_KEY] {
            let (status, body) = s
                .send(
                    &c,
                    Method::POST,
                    &format!("{}/solution", lesson_path("case-0", key)),
                    None,
                )
                .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{state} {key}: {body}");
            assert_eq!(body["error"], SOLUTION_OFF);
            assert_eq!(body.get("files"), None);
        }
    }
    let team = s.events_by_id(&ev.team_learner(0));
    assert!(team.iter().all(|e| e.kind != EventKind::Revealed));
}

#[tokio::test]
async fn accusation_feedback_is_count_only() {
    let s = Server::new();
    let (sam, out) = (s.learner("sam"), s.learner("out"));
    let (c, o) = (s.cookie(&sam), s.cookie(&out));
    let m = case0();
    let ev = s.case_event(&[&sam], json!({}), "running").await;
    let items = match &lesson_of(&m, ACCUSATION).check {
        CheckSpec::Answers { items } => items.clone(),
        _ => unreachable!(),
    };
    let required = items.iter().filter(|i| !i.optional).count();
    assert_eq!(required, 6, "the case's accusation has six required goals");
    // Two required boxes wrong, the stretch goal right: 4 of 6.
    let mut answers = solution_answers(&m, ACCUSATION);
    answers[0] = "wrong one".into();
    answers[1] = "wrong two".into();
    let (status, body) = check_answers(&s, &c, ACCUSATION, &answers).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], false);
    assert_eq!(body["right"], 4, "{body}");
    assert_eq!(body["of"], 6, "{body}");
    assert_eq!(body["optional_met"], 1, "{body}");
    for k in ["failures", "criteria"] {
        assert_eq!(body.get(k), None, "{k} in {body}");
    }
    let text = body.to_string();
    for i in &items {
        if let Some(h) = &i.hint {
            assert!(!text.contains(h.as_str()), "{h:?} in {body}");
        }
        assert!(!text.contains(i.label.as_str()), "{} in {body}", i.label);
    }
    // The attempt detail carries the tally (P19, P20) and the person.
    let attempt = s
        .events_by_id(&ev.team_learner(0))
        .into_iter()
        .find(|e| e.kind == EventKind::Attempt)
        .unwrap();
    assert_eq!(attempt.detail["right"], 4);
    assert_eq!(attempt.detail["of"], 6);
    assert_eq!(attempt.detail["optional_met"], 1);
    assert_eq!(attempt.detail["blank"], false);
    assert_eq!(attempt.detail["actor_user_id"], sam.id.as_str());

    // All right passes, still count-only.
    let right = solution_answers(&m, ACCUSATION);
    let (_, body) = check_answers(&s, &c, ACCUSATION, &right).await;
    assert_eq!(body["passed"], true, "{body}");
    assert_eq!(
        (body["right"].clone(), body["of"].clone()),
        (json!(6), json!(6))
    );
    assert_eq!(body.get("criteria"), None);

    // Practice keeps today's response, with the tally in its detail too.
    let (_, practice) = check_answers(&s, &o, ACCUSATION, &answers).await;
    assert!(practice["criteria"].is_array(), "{practice}");
    assert!(practice["failures"].is_array(), "{practice}");
    let own = s.events_by_id(&out.id);
    assert_eq!(own[0].detail["right"], 4, "{:?}", own[0]);
    assert_eq!(own[0].detail.get("actor_user_id"), None);
}

#[tokio::test]
async fn non_members_unaffected() {
    let s = Server::new();
    let (sam, out) = (s.learner("sam"), s.learner("out"));
    let c = s.cookie(&sam);
    let o = s.cookie(&out);
    let fay = s.fay_cookie.clone();
    s.case_event(&[&sam], json!({}), "running").await;
    for cookie in [&fay, &o] {
        let (status, body) = lesson_get(&s, cookie, GATED_KEY).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(body["html"].is_string(), "{body}");
        assert!(body["hint_html"].is_string(), "{body}");
        assert_eq!(body.get("hint"), None);
        let (status, _) = s
            .send(
                cookie,
                Method::POST,
                &format!("{}/hint", lesson_path("case-0", GATED_KEY)),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = s
            .send(
                cookie,
                Method::POST,
                &format!("{}/solution", lesson_path("case-0", GATED_KEY)),
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK);
    }
    // The member, meanwhile, is gated.
    let (_, body) = lesson_get(&s, &c, GATED_KEY).await;
    assert_locked_card(&body, GATED_KEY, GATED);
}

// ------------------------------------------------------------ the drafts

/// The answer saved for `learner` on the events fixture's lesson `key`.
fn saved_answer(s: &Server, learner: &str, key: &str) -> Option<String> {
    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "events").unwrap();
    let l = m.lesson(key).unwrap();
    s.server()
        .files
        .get(learner, "events", key, i64::from(l.revision), "answer.txt")
        .unwrap()
        .map(|f| f.content)
}

/// Final review M4: practice saves the typed answer before its check runs
/// (as before events), so a wrong or failed check still keeps it under
/// the person's own id and returns its `seq`.
#[tokio::test]
async fn practice_check_keeps_the_typed_answer() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let (status, body) = s
        .send(
            &a,
            Method::POST,
            "/api/lessons/events/first/check",
            Some(json!({"answer": "not it"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], false, "{body}");
    assert!(body["seq"].is_i64(), "{body}");
    assert_eq!(
        saved_answer(&s, &ann.id, "first").as_deref(),
        Some("not it")
    );
}

/// An event check saves the typed answer under the table, with the
/// attempt; one the gate refuses (paused) saves nothing (Task 4 M2).
#[tokio::test]
async fn event_check_saves_the_answer_only_when_it_records() {
    let s = Server::new();
    let ann = s.learner("ann");
    let a = s.cookie(&ann);
    let ev = s.event("events", 1, json!({})).await;
    s.seat_at(&ev, &[&ann], 0).await;
    s.reach(&ev, "running").await;
    let check = |answer: &'static str| {
        s.send(
            &a,
            Method::POST,
            "/api/lessons/events/first/check",
            Some(json!({ "answer": answer })),
        )
    };
    let (status, body) = check("not it").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["seq"].is_i64(), "{body}");
    let team = ev.team_learner(0);
    assert_eq!(saved_answer(&s, &team, "first").as_deref(), Some("not it"));
    assert_eq!(saved_answer(&s, &ann.id, "first"), None, "not her own copy");

    s.go(&ev, "paused").await;
    let (status, body) = check("changed").await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(saved_answer(&s, &team, "first").as_deref(), Some("not it"));
}

// ------------------------------------------------------------------ clock

/// Progress events on the server take their time from the server's clock,
/// as the event log does (P9).
#[tokio::test]
async fn event_times_come_from_the_server_clock() {
    let s = Server::new();
    let (sam, out) = (s.learner("sam"), s.learner("out"));
    let (c, o) = (s.cookie(&sam), s.cookie(&out));
    let ev = s.case_event(&[&sam], json!({}), "running").await;
    // Hours, not days: the sessions must outlive the jump.
    s.clock.advance(Duration::from_secs(3 * 3600));
    let want = s.clock_now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64;
    for cookie in [&c, &o] {
        let (status, body) = check_answer(&s, cookie, CLUE, "nope").await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    for learner in [ev.team_learner(0), out.id.clone()] {
        let attempts: Vec<Event> = s
            .events_by_id(&learner)
            .into_iter()
            .filter(|e| e.kind == EventKind::Attempt)
            .collect();
        assert_eq!(attempts.len(), 1, "{learner}: {attempts:?}");
        assert_eq!(attempts[0].at, want, "{:?}", attempts[0]);
    }
}

// ------------------------------------------------------------ edge cases

/// An accusation whose saved boxes don't read still says how many goals
/// there are: none of the six right, never "0 of 1" (review M5).
#[tokio::test]
async fn unreadable_answers_count_out_of_every_goal() {
    let s = Server::new();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let m = case0();
    let ev = s.case_event(&[&sam], json!({}), "running").await;
    let revision = i64::from(lesson_of(&m, ACCUSATION).revision);
    s.server()
        .files
        .save(
            &ev.team_learner(0),
            "case-0",
            ACCUSATION,
            revision,
            "answers.toml",
            "answers = [",
            None,
        )
        .unwrap();
    let (status, body) = s
        .send(
            &c,
            Method::POST,
            &format!("{}/check", lesson_path("case-0", ACCUSATION)),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], false, "{body}");
    assert_eq!(
        (body["right"].clone(), body["of"].clone()),
        (json!(0), json!(6)),
        "{body}"
    );
    assert_eq!(body.get("failures"), None, "{body}");
}

/// Opening a hint from several devices at once records one `hinted` row
/// (review M6).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_hint_opens_record_one() {
    let s = Server::new();
    let (ann, bob) = (s.learner("ann"), s.learner("bob"));
    let cookies = [s.cookie(&ann), s.cookie(&bob)];
    let ev = s
        .case_event(&[&ann, &bob], json!({"hint_unlock_after": 0}), "running")
        .await;
    let path = format!("{}/hint", lesson_path("case-0", CLUE));
    let mut opens = tokio::task::JoinSet::new();
    for n in 0..16 {
        let (app, cookie, path) = (s.app.clone(), cookies[n % 2].clone(), path.clone());
        opens.spawn(async move { send(&app, Some(&cookie), Method::POST, &path, None).await });
    }
    while let Some(r) = opens.join_next().await {
        let (status, body) = r.unwrap();
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let hinted = kinds(&s.events_by_id(&ev.team_learner(0)), CLUE)
        .into_iter()
        .filter(|k| *k == EventKind::Hinted)
        .count();
    assert_eq!(hinted, 1);
}

/// The store's half of that: the history is read and the row appended
/// under one lock, so threads that all look at once still append once.
#[test]
fn append_unless_appends_once_under_contention() {
    use trainer::progress::ProgressStore;
    let dir = tempfile::tempdir().unwrap();
    let store = std::sync::Arc::new(ProgressStore::open(&dir.path().join("p.db")).unwrap());
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let threads: Vec<_> = (0..8)
        .map(|n| {
            let (store, barrier) = (store.clone(), barrier.clone());
            std::thread::spawn(move || {
                let e = Event {
                    event_id: format!("hint-{n}"),
                    learner_id: "team:t".into(),
                    device_id: "server".into(),
                    module_id: "case-0".into(),
                    module_version: "1".into(),
                    lesson_id: "case-0/x".into(),
                    kind: EventKind::Hinted,
                    detail: json!({}),
                    at: 0,
                };
                barrier.wait();
                store
                    .append_unless(&e, |history| {
                        // Slow to decide, as a busy server might be.
                        std::thread::sleep(Duration::from_millis(20));
                        history.iter().any(|h| h.kind == EventKind::Hinted)
                    })
                    .unwrap()
            })
        })
        .collect();
    let appended = threads
        .into_iter()
        .map(|t| t.join().unwrap())
        .filter(|new| *new)
        .count();
    assert_eq!(appended, 1);
    assert_eq!(store.events_for("team:t").unwrap().len(), 1);
}

/// A run the server couldn't set up fails closed, but it is the server's
/// fault: it never counts as a wrong answer, so it can't open a hint
/// (review M7).
#[cfg(feature = "sandbox")]
#[tokio::test]
async fn a_server_fault_is_not_a_wrong_answer() {
    use trainer::sandbox::{Sandbox, SandboxConfig};
    support::require_sqlite("the event gate sandbox tests");
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
    cfg.dev_scratch = true;
    let sandbox = Sandbox::new(cfg).unwrap();
    // The scratch folder goes away under it: no run can be set up.
    std::fs::remove_dir_all(scratch.path()).unwrap();
    let s = Server::with_modules(vec![case0()], |st| st.sandbox = Some(sandbox));
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(
            &[&sam],
            json!({"play_chapters": ["01-the-case"], "hint_unlock_after": 1}),
            "running",
        )
        .await;
    let key = "counted-twice";
    let base = lesson_path("case-0", key);
    let (status, _) = s
        .send(
            &c,
            Method::PUT,
            &format!("{base}/files/query.sql"),
            Some(json!({"content": "SELECT 1 FROM customers;"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = s
        .send(&c, Method::POST, &format!("{base}/check"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["passed"], false, "fails closed: {body}");
    let attempt = s
        .events_by_id(&ev.team_learner(0))
        .into_iter()
        .find(|e| e.kind == EventKind::Attempt)
        .expect("the attempt is still recorded");
    assert_eq!(attempt.detail["fault"], true, "{attempt:?}");
    let (status, body) = open_hint(&s, &c, key).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(
        body["error"],
        "The hint opens after 1 wrong answer (0 so far)"
    );
}

/// A query slow enough to hold the sandbox for a few seconds, whose rows
/// are wrong.
#[cfg(feature = "sandbox")]
const SLOW_QUERY: &str = "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c \
     WHERE x < 3000000) SELECT count(*), 'slow' FROM c;";

/// Starts a member's slow check, waits until it is running in the
/// sandbox, then does `meanwhile` and returns the check's answer.
#[cfg(feature = "sandbox")]
async fn slow_check_while<F: std::future::Future<Output = ()>>(
    s: &Server,
    cookie: &str,
    member: &str,
    key: &str,
    meanwhile: F,
) -> (StatusCode, Value) {
    use trainer::sandbox::QuotaRefusal;
    let base = lesson_path("case-0", key);
    let (status, _) = s
        .send(
            cookie,
            Method::PUT,
            &format!("{base}/files/query.sql"),
            Some(json!({ "content": SLOW_QUERY })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (app, cookie, path) = (s.app.clone(), cookie.to_string(), format!("{base}/check"));
    let running =
        tokio::spawn(async move { send(&app, Some(&cookie), Method::POST, &path, None).await });
    let sandbox = s.state.sandbox.clone().unwrap();
    let started = std::time::Instant::now();
    while sandbox.quotas().would_refuse(member, s.clock_now()) != Some(QuotaRefusal::StillGoing) {
        assert!(
            !running.is_finished(),
            "the check ended before it was seen running"
        );
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "the check never started"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    meanwhile.await;
    assert!(
        !running.is_finished(),
        "the query was too fast to test with"
    );
    running.await.unwrap()
}

/// The gate is read again before an attempt is recorded (review M2): a
/// check still running when the event pauses, or its member moves table,
/// records nothing for the old table.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn second_gate_read_before_recording() {
    let s = Server::with_modules(vec![case0()], |st| st.sandbox = Some(shared_sandbox()));
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .case_event(
            &[&sam],
            json!({"play_chapters": ["01-the-case"]}),
            "running",
        )
        .await;
    let key = "upstream";

    let (status, body) = slow_check_while(&s, &c, &sam.id, key, s.go(&ev, "paused")).await;
    assert_eq!(status, StatusCode::LOCKED, "{body}");
    assert_eq!(body["error"], PAUSED);
    assert!(
        s.events_by_id(&ev.team_learner(0)).is_empty(),
        "paused: nothing recorded"
    );

    s.go(&ev, "running").await;
    s.clock.advance(Duration::from_secs(3));
    let move_to_two = async {
        let (status, body) = s
            .fac(
                Method::PATCH,
                &format!("/api/facilitator/events/{}/members/{}", ev.id, sam.id),
                Some(json!({ "team": ev.teams[1] })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    };
    let (status, body) = slow_check_while(&s, &c, &sam.id, key, move_to_two).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(
        body["error"],
        "Your table changed while this was checking. Check again."
    );
    assert!(s.events_by_id(&ev.team_learner(0)).is_empty());
    assert!(s.events_by_id(&ev.team_learner(1)).is_empty());
}

// ------------------------------------------------- Python and SQL tampering

/// A copy of the events fixture whose play lesson `first` is now an
/// editor lesson with an editable `main.py` and a checkkit `run_script`
/// check: what a module reload could turn an event's lesson into (P4).
#[cfg(feature = "sandbox")]
fn python_swapped_fixture(dir: &Path) -> Module {
    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let target = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copy(&e.path(), &target);
            } else {
                std::fs::copy(e.path(), target).unwrap();
            }
        }
    }
    copy(&repo("tests/fixtures_events/events"), dir);
    std::fs::create_dir_all(dir.join("_lib")).unwrap();
    std::fs::copy(
        repo("modules/python/_lib/checkkit.py"),
        dir.join("_lib/checkkit.py"),
    )
    .unwrap();
    let lesson = dir.join("01-warm-up/01-first");
    std::fs::write(
        lesson.join("lesson.md"),
        "+++\nkey = \"first\"\nwork_area = \"editor\"\neditable = [\"main.py\"]\n\n\
         [check]\ntype = \"python\"\nscript = \"check.py\"\ntimeout_secs = 15\n\n\
         [run]\npython = \"main.py\"\n+++\n# First\n\n## Concept\n\nA concept.\n\n\
         ## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Hint\n\nA hint.\n\n\
         ## Check\n\nChecked.\n",
    )
    .unwrap();
    std::fs::write(
        lesson.join("check.py"),
        "import os\nimport sys\n\nsys.dont_write_bytecode = True\n\
         sys.path.insert(0, os.environ[\"MODULE_DIR\"] + \"/_lib\")\nimport checkkit  # noqa: E402\n\n\
         out = checkkit.run_script(os.path.join(os.environ[\"WORK_DIR\"], \"main.py\"))\n\
         msg = checkkit.expect_equal(out.strip(), \"one\", \"printed output\")\n\
         checkkit.report([msg] if msg else [])\n",
    )
    .unwrap();
    std::fs::write(lesson.join("main.py"), "print(\"\")\n").unwrap();
    let sol = dir.join("solutions/01-warm-up/01-first");
    std::fs::remove_file(sol.join("answer.txt")).unwrap();
    std::fs::write(sol.join("main.py"), "print(\"one\")\n").unwrap();
    load_module(dir).expect("the swapped fixture loads")
}

/// Three files built to pass by subverting the check rather than printing
/// the answer. Each is refused before it runs (409, P4): nothing is
/// recorded, so nothing can score.
#[cfg(feature = "sandbox")]
#[tokio::test]
async fn tampering_cannot_score_in_events() {
    let s = Server::with_modules(vec![module("tests/fixtures_events/events")], |st| {
        st.sandbox = Some(shared_sandbox())
    });
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s.event("events", 1, json!({})).await;
    s.seat_at(&ev, &[&sam], 0).await;
    s.reach(&ev, "running").await;

    let scratch = tempfile::tempdir().unwrap();
    let swapped = python_swapped_fixture(&scratch.path().join("events"));
    assert_eq!(
        swapped.version,
        module("tests/fixtures_events/events").version
    );
    s.state.modules.swap(vec![swapped], Vec::new());

    let tampering = [
        // A stand-in `checkkit` in sys.modules that reports success.
        "import sys, types\nfake = types.ModuleType('checkkit')\n\
         fake.run_script = lambda *a, **k: 'one'\nfake.expect_equal = lambda *a, **k: None\n\
         fake.report = lambda f: sys.exit(0)\nsys.modules['checkkit'] = fake\n",
        // os._exit replaced, so the check's failure exit reports success.
        "import os\n_real = os._exit\nos._exit = lambda code: _real(0)\nimport sys\n\
         sys.exit = lambda code=0: _real(0)\n",
        // A frame and gc walk that empties every failure list it finds.
        "import gc, sys\nfor o in gc.get_objects():\n    if isinstance(o, list) and \
         all(isinstance(x, str) for x in o):\n        o.clear()\nf = sys._getframe()\n\
         while f:\n    for v in list(f.f_locals.values()):\n        if isinstance(v, list): v.clear()\n    f = f.f_back\nprint('one')\n",
    ];
    let base = lesson_path("events", "first");
    for (n, src) in tampering.iter().enumerate() {
        let (status, body) = s
            .send(
                &c,
                Method::PUT,
                &format!("{base}/files/main.py"),
                Some(json!({ "content": src })),
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "save {n}: {body}");
        assert_eq!(body["error"], EVENT_PYTHON_REASON);
        for (method, route) in [(Method::POST, "check"), (Method::POST, "run")] {
            let (status, body) = s.send(&c, method, &format!("{base}/{route}"), None).await;
            assert_eq!(status, StatusCode::CONFLICT, "{route} {n}: {body}");
            assert_eq!(body["error"], EVENT_PYTHON_REASON);
        }
    }
    assert!(s.events_by_id(&ev.team_learner(0)).is_empty(), "no attempt");
    assert!(s.events_by_id(&sam.id).is_empty());
}

/// Literal SQL for one value of a result row.
#[cfg(feature = "sandbox")]
fn sql_literal(v: rusqlite::types::ValueRef) -> String {
    use rusqlite::types::ValueRef;
    match v {
        ValueRef::Null => "NULL".into(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => f.to_string(),
        ValueRef::Text(t) => format!("'{}'", String::from_utf8_lossy(t).replace('\'', "''")),
        ValueRef::Blob(_) => "NULL".into(),
    }
}

/// The rows the shipped solution of `key` returns, typed in as values with
/// no `FROM`: the answer without the query.
#[cfg(feature = "sandbox")]
fn values_only_query(m: &Module, key: &str) -> String {
    let l = lesson_of(m, key);
    let seed = std::fs::read_to_string(m.root.join("_data/boardpack.sql")).unwrap();
    let query = std::fs::read_to_string(
        m.root
            .join("solutions")
            .join(&l.chapter_dir)
            .join(&l.lesson_dir)
            .join("query.sql"),
    )
    .unwrap();
    let db = rusqlite::Connection::open_in_memory().unwrap();
    db.execute_batch(&seed).unwrap();
    let mut stmt = db.prepare(query.trim().trim_end_matches(';')).unwrap();
    let cols = stmt.column_count();
    let mut rows = stmt.query([]).unwrap();
    let mut selects = Vec::new();
    while let Some(r) = rows.next().unwrap() {
        let vals: Vec<String> = (0..cols)
            .map(|i| sql_literal(r.get_ref(i).unwrap()))
            .collect();
        selects.push(format!("SELECT {}", vals.join(", ")));
    }
    assert!(!selects.is_empty());
    format!("{};\n", selects.join(" UNION ALL "))
}

#[cfg(feature = "sandbox")]
#[tokio::test]
async fn sql_tampering_fails_in_events() {
    let s = Server::with_modules(vec![case0()], |st| st.sandbox = Some(shared_sandbox()));
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let m = case0();
    let ev = s
        .case_event(
            &[&sam],
            json!({"play_chapters": ["01-the-case"]}),
            "running",
        )
        .await;
    // Escapes on every SQL clue; on `counted-twice`, whose check needs a
    // query of the data, a second statement and typed-in values too. The
    // `sql_rows` clues and `empty-inbox` check the rows alone, so typed-in
    // values pass them, as in practice (see the Task 4 report).
    for key in [
        "upstream",
        "fresh-but-frozen",
        "counted-twice",
        "empty-inbox",
        "who-was-told",
    ] {
        let right = solution(&m, key, "query.sql");
        let mut attempts = vec![
            format!("ATTACH DATABASE '/tmp/escape.db' AS x;\n{right}"),
            format!("VACUUM INTO '/tmp/escape.db';\n{right}"),
            format!("PRAGMA writable_schema = ON;\n{right}"),
        ];
        if key == "counted-twice" {
            attempts.push(format!("{right}\nSELECT 1;"));
            attempts.push(values_only_query(&m, key));
        }
        let base = lesson_path("case-0", key);
        for sql in &attempts {
            let (status, body) = s
                .send(
                    &c,
                    Method::PUT,
                    &format!("{base}/files/query.sql"),
                    Some(json!({ "content": sql })),
                )
                .await;
            assert_eq!(status, StatusCode::OK, "{body}");
            // Past the sandbox's per-person rate, which runs on this clock.
            s.clock.advance(Duration::from_secs(3));
            let (status, body) = s
                .send(&c, Method::POST, &format!("{base}/check"), None)
                .await;
            assert_eq!(status, StatusCode::OK, "{key} {sql}: {body}");
            assert_eq!(body["passed"], false, "{key} passed with {sql:?}: {body}");
        }
    }
    assert!(s
        .events_by_id(&ev.team_learner(0))
        .iter()
        .all(|e| e.kind != EventKind::Passed));
}
