//! Phase 11 Task 2: choice lessons through the routes, on the local app
//! and the server. The page gets the questions and lettered options but
//! never the key; picks are stored and checked like answers boxes; a
//! passed question earns its options' `why` lines; Show answer lists the
//! key; event mode withholds hints and replies count-only on the
//! accusation (design sections 3.3 to 3.7).

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::web::{app, AppState, SharedModules};

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

#[path = "support/events.rs"]
mod events;
use events::{module, Server};

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";
const FIXTURES: &str = "tests/fixtures_choice_api";
const PICK: &str = "/api/lessons/choice-api/pick";
const FINAL: &str = "/api/lessons/choice-api/final";
const UNSAFE: &str = "/api/lessons/choice-api/unsafe";

/// The fixture's `why` sentences, each marked with a word found nowhere else.
const WHY_MARKS: [&str; 4] = ["ZEBRA", "QUOKKA", "WOMBAT", "PLATYPUS"];

// ------------------------------------------------------------ local app

struct Local {
    app: Router,
    _data: tempfile::TempDir,
}

fn local() -> Local {
    let data = tempfile::tempdir().unwrap();
    let (modules, errors) = load_modules(Path::new(FIXTURES));
    assert!(errors.is_empty(), "{errors:?}");
    let modules = Arc::new(SharedModules::new(modules, Vec::new()));
    let state = AppState::local(modules, data.path(), 4747, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    Local {
        app: app(state),
        _data: data,
    }
}

async fn send(app: &Router, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("origin", ORIGIN);
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// Whether `v` holds an object key `key` anywhere.
fn has_key(v: &Value, key: &str) -> bool {
    match v {
        Value::Object(o) => o.contains_key(key) || o.values().any(|x| has_key(x, key)),
        Value::Array(a) => a.iter().any(|x| has_key(x, key)),
        _ => false,
    }
}

#[tokio::test]
async fn lesson_json_has_options_but_no_key() {
    let f = local();
    let (status, v) = send(&f.app, "GET", PICK, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let items = v["choice_items"].as_array().expect("choice_items");
    assert_eq!(items.len(), 2, "{v}");
    assert_eq!(items[0]["label"], "Item 1");
    assert_eq!(items[0]["optional"], false);
    assert_eq!(items[0]["choose"], 1);
    assert!(
        items[0]["question_html"]
            .as_str()
            .unwrap()
            .contains("<strong>lost</strong>"),
        "{v}"
    );
    let letters: Vec<&str> = items[0]["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["letter"].as_str().unwrap())
        .collect();
    assert_eq!(letters, ["a", "b", "c"]);
    assert!(items[0]["options"][1]["text_html"]
        .as_str()
        .unwrap()
        .contains("Integrity"));
    assert_eq!(items[1]["optional"], true);
    assert_eq!(items[1]["choose"], 2);
    assert_eq!(items[1]["options"].as_array().unwrap().len(), 4);

    assert_eq!(v["goals"], json!(["Item 1", "Item 2"]), "{v}");
    assert_eq!(v["stretch"], json!([false, true]), "{v}");
    assert_eq!(v["answer_boxes"], json!([]), "{v}");

    let text = v.to_string();
    assert!(!has_key(&v, "correct"), "{v}");
    assert!(!has_key(&v, "why"), "{v}");
    assert!(!text.contains("\"correct\"") && !text.contains("\"why\""));
    for w in WHY_MARKS {
        assert!(!text.contains(w), "{w} in {v}");
    }
}

#[tokio::test]
async fn markdown_is_sanitised() {
    let f = local();
    let (status, v) = send(&f.app, "GET", UNSAFE, None).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let item = &v["choice_items"][0];
    let q = item["question_html"].as_str().unwrap();
    assert!(!q.contains("<script"), "{q}");
    for o in item["options"].as_array().unwrap() {
        let t = o["text_html"].as_str().unwrap();
        assert!(!t.contains("<img"), "{t}");
    }
    let body = json!({"answers": ["a"]});
    let (status, v) = send(&f.app, "POST", &format!("{UNSAFE}/check"), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let html = v["criteria"][0]["why"][0]["html"]
        .as_str()
        .expect("why html");
    assert!(!html.contains("<script"), "{html}");
}

#[tokio::test]
async fn pass_returns_rendered_why() {
    let f = local();
    let body = json!({"answers": ["b", "b,d"]});
    let (status, v) = send(&f.app, "POST", &format!("{PICK}/check"), Some(body)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let why = v["criteria"][0]["why"].as_array().expect("why on a pass");
    assert_eq!(why.len(), 2, "{v}");
    assert_eq!(why[0]["letter"], "a");
    assert_eq!(why[1]["letter"], "b");
    let html = why[1]["html"].as_str().unwrap();
    assert!(html.contains("<strong>altered</strong>"), "{html}");
    assert!(html.starts_with("<p>"), "{html}");
    assert_eq!(why[1].get("why"), None, "raw Markdown never sent: {v}");
    let stretch = v["criteria"][1]["why"].as_array().unwrap();
    assert_eq!(stretch.len(), 1);
    assert_eq!(stretch[0]["letter"], "d");
}

#[tokio::test]
async fn fail_returns_no_why_and_no_letter() {
    let f = local();
    let body = json!({"answers": ["a", "b,c"]});
    let (_, v) = send(&f.app, "POST", &format!("{PICK}/check"), Some(body)).await;
    assert_eq!(v["passed"], false, "{v}");
    assert!(!has_key(&v, "why"), "{v}");
    assert!(!has_key(&v, "letter"), "{v}");
    assert_eq!(
        v["criteria"][0]["failures"],
        json!(["that isn't right — the doses were changed"]),
        "{v}"
    );
    assert_eq!(
        v["criteria"][1]["failures"],
        json!(["that isn't right"]),
        "{v}"
    );
    for w in WHY_MARKS {
        assert!(!v.to_string().contains(w), "{w} in {v}");
    }
}

#[tokio::test]
async fn picks_round_trip() {
    let f = local();
    let (status, v) = send(
        &f.app,
        "PUT",
        &format!("{PICK}/answers"),
        Some(json!({"answers": ["b", "b,d"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = send(&f.app, "GET", &format!("{PICK}/answers"), None).await;
    assert_eq!(v["answers"], json!(["b", "b,d"]), "{v}");
    let (_, v) = send(&f.app, "POST", &format!("{PICK}/check"), Some(json!({}))).await;
    assert_eq!(v["passed"], true, "{v}");
    assert_eq!(v["criteria"][1]["passed"], true, "{v}");
}

#[tokio::test]
async fn too_many_picks_is_a_bad_request() {
    let f = local();
    let body = json!({"answers": ["b", "b,d", "a"]});
    let (status, v) = send(&f.app, "POST", &format!("{PICK}/check"), Some(body)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{v}");
}

#[tokio::test]
async fn show_answer_lists_the_key() {
    let f = local();
    let body = json!({"answers": ["a", ""]});
    let (_, v) = send(&f.app, "POST", &format!("{PICK}/check"), Some(body)).await;
    assert_eq!(v["passed"], false, "{v}");
    let (status, v) = send(&f.app, "POST", &format!("{PICK}/solution"), Some(json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"files": [{"name": "Answers", "content": "Item 1: b\nItem 2: b, d\n"}]})
    );
}

#[tokio::test]
async fn preview_check_renders_why() {
    let f = local();
    let (status, v) = send(
        &f.app,
        "POST",
        &format!("{PICK}/preview-check"),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    assert!(v["criteria"][0]["why"][1]["html"].is_string(), "{v}");
}

// --------------------------------------------------------------- server

fn server() -> Server {
    Server::with_modules(vec![module("tests/fixtures_choice_api/quiz")], |_| {})
}

#[tokio::test]
async fn server_pass_returns_rendered_why_and_round_trips() {
    let s = server();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let (status, v) = s
        .send(
            &c,
            Method::PUT,
            &format!("{PICK}/answers"),
            Some(json!({"answers": ["b", "b,d"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s
        .send(&c, Method::GET, &format!("{PICK}/answers"), None)
        .await;
    assert_eq!(v["answers"], json!(["b", "b,d"]), "{v}");
    let (status, v) = s
        .send(&c, Method::POST, &format!("{PICK}/check"), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    assert!(v["criteria"][0]["why"][1]["html"]
        .as_str()
        .unwrap()
        .contains("<strong>altered</strong>"));
    let (_, v) = s.send(&c, Method::GET, PICK, None).await;
    assert_eq!(v["choice_items"][0]["options"][2]["letter"], "c", "{v}");
    assert!(!has_key(&v, "correct") && !has_key(&v, "why"), "{v}");
    let (_, v) = s
        .send(&c, Method::POST, &format!("{PICK}/solution"), None)
        .await;
    assert_eq!(v["files"][0]["content"], "Item 1: b\nItem 2: b, d\n", "{v}");
}

#[tokio::test]
async fn revision_two_ignores_revision_one_answers() {
    let s = server();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    s.server()
        .files
        .save(
            &sam.id,
            "choice-api",
            "pick",
            1,
            "answers.toml",
            "answers = [\"It's c\"]\n",
            None,
        )
        .unwrap();
    let (status, v) = s
        .send(&c, Method::GET, &format!("{PICK}/answers"), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["answers"], json!([]), "{v}");
    let (_, v) = s
        .send(&c, Method::POST, &format!("{PICK}/check"), Some(json!({})))
        .await;
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(
        v["criteria"][0]["failures"],
        json!(["pick an answer first"]),
        "{v}"
    );
}

#[tokio::test]
async fn event_count_only_has_no_why() {
    let s = server();
    let sam = s.learner("sam");
    let c = s.cookie(&sam);
    let ev = s
        .event(
            "choice-api",
            2,
            json!({"play_chapters": ["01-play"], "gated_chapters": ["02-after"],
                   "hint_unlock_after": 3}),
        )
        .await;
    s.seat_at(&ev, &[&sam], 0).await;
    s.reach(&ev, "running").await;

    // The accusation: count-only, pass or fail.
    for (answers, passed) in [(json!(["b"]), false), (json!(["a"]), true)] {
        let (status, v) = s
            .send(
                &c,
                Method::POST,
                &format!("{FINAL}/check"),
                Some(json!({ "answers": answers })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], passed, "{v}");
        let mut keys: Vec<&str> = v
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .filter(|k| !matches!(*k, "xp_awarded" | "seq" | "conflict"))
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, ["of", "optional_met", "passed", "right"], "{v}");
        assert!(!v.to_string().contains("PLATYPUS"), "{v}");
    }

    // Another lesson, hints still locked: the failure lacks its hint, and a
    // passed question keeps its `why` (earned by passing).
    let (_, v) = s
        .send(
            &c,
            Method::POST,
            &format!("{PICK}/check"),
            Some(json!({"answers": ["a", "b,d"]})),
        )
        .await;
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(
        v["criteria"][0]["failures"],
        json!(["that isn't right"]),
        "{v}"
    );
    assert!(!v.to_string().contains("the doses were changed"), "{v}");
    assert!(v["criteria"][1]["why"][0]["html"].is_string(), "{v}");

    // Show answer is off for members.
    let (status, _) = s
        .send(&c, Method::POST, &format!("{PICK}/solution"), None)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
