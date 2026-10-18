//! Per-user memory on the server (design §3.11): working files, answer
//! drafts and preferences live in `progress.db`, never in `{data}/work`.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, HeaderValue, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::files::{FileError, FileStore, PutOutcome};
use trainer::accounts::UserRole;
use trainer::module::load_modules;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const KB: usize = 1024;

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let p = entry.unwrap().path();
        let dest = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &dest);
        } else {
            std::fs::copy(&p, &dest).unwrap();
        }
    }
}

struct Server {
    /// Every request carries the signed-in learner's session cookie.
    app: Router,
    state: AppState,
    user_id: String,
    data: tempfile::TempDir,
    modules: tempfile::TempDir,
}

impl Server {
    fn new() -> Self {
        let modules = tempfile::tempdir().unwrap();
        copy_dir(Path::new("tests/fixtures_server"), modules.path());
        let data = tempfile::tempdir().unwrap();
        let (loaded, errors) = load_modules(modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: modules.path().to_path_buf(),
        };
        let state = AppState::server(Arc::new(SharedModules::new(loaded, errors)), config).unwrap();
        let server = state.server.as_ref().unwrap();
        let user = server
            .accounts
            .create_user("alex", "Alex", None, &[UserRole::Learner])
            .unwrap();
        let (secret, _) = server.sessions.create(&user.id).unwrap();
        let cookie: HeaderValue = format!("trainer_session={secret}").parse().unwrap();
        let app = app(state.clone()).layer(axum::middleware::map_request(
            move |mut req: Request<Body>| {
                let cookie = cookie.clone();
                async move {
                    req.headers_mut().insert(header::COOKIE, cookie);
                    req
                }
            },
        ));
        Server {
            app,
            state,
            user_id: user.id,
            data,
            modules,
        }
    }

    fn files(&self) -> &FileStore {
        &self.state.server.as_ref().unwrap().files
    }

    async fn send(&self, req: Request<Body>) -> (StatusCode, Value) {
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, path: &str) -> (StatusCode, Value) {
        self.send(
            Request::get(path)
                .header("host", HOST)
                .body(Body::empty())
                .unwrap(),
        )
        .await
    }

    async fn json(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.send(
            Request::builder()
                .method(method)
                .uri(path)
                .header("host", HOST)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
    }

    async fn delete(&self, path: &str) -> StatusCode {
        self.send(
            Request::delete(path)
                .header("host", HOST)
                .header("origin", ORIGIN)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .0
    }

    /// Rewrites a lesson's front matter and reloads the modules.
    fn set_revision(&self, lesson: &str, revision: u32) {
        let path = self
            .modules
            .path()
            .join("mem/01-ch")
            .join(lesson)
            .join("lesson.md");
        let text = std::fs::read_to_string(&path).unwrap();
        let text = text.replacen("+++\n", &format!("+++\nrevision = {revision}\n"), 1);
        std::fs::write(&path, text).unwrap();
        let (loaded, errors) = load_modules(self.modules.path());
        assert!(errors.is_empty(), "{errors:?}");
        self.state.modules.swap(loaded, errors);
    }
}

const NOTES: &str = "/api/lessons/mem/03-notes/files/notes.md";

#[tokio::test]
async fn file_put_and_get_round_trip_per_revision() {
    let s = Server::new();
    let (status, v) = s.get(NOTES).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "# Notes\n", "the starter before any save");

    let (status, v) = s.json("PUT", NOTES, json!({"content": "mine"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "mine");

    // A new revision of the lesson starts again from its starter...
    s.set_revision("03-notes", 2);
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "# Notes\n");
    s.json("PUT", NOTES, json!({"content": "second"})).await;
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "second");
    // ...and the old revision's copy is kept apart.
    let old = s
        .files()
        .get(&s.user_id, "mem", "03-notes", 1, "notes.md")
        .unwrap()
        .unwrap();
    assert_eq!(old.content, "mine");
    assert!(!s.data.path().join("work").exists());
}

#[tokio::test]
async fn stale_base_with_different_content_keeps_both() {
    let s = Server::new();
    let f = s.files();
    let u = &s.user_id;
    let put = |content: &str, at: i64, device: &str, base: Option<i64>| {
        f.put(
            u, "mem", "03-notes", 1, "notes.md", content, at, device, base,
        )
        .unwrap()
    };
    let PutOutcome::Stored { seq: first } = put("A", 100, "dev-a", None) else {
        panic!("first write is stored")
    };
    // Same base: a plain update.
    let PutOutcome::Stored { seq: second } = put("A2", 110, "dev-a", Some(first)) else {
        panic!("a write on the current base is stored")
    };
    assert!(second > first);

    // Device B edited from the first base, later: it wins the name, and
    // A's version is kept as the conflict copy.
    match put("B", 200, "dev-b", Some(first)) {
        PutOutcome::Conflict {
            winner_seq,
            loser_name,
        } => {
            assert_eq!(loser_name, "notes.md.conflict");
            let won = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
            assert_eq!(won.content, "B");
            assert_eq!(won.seq, winner_seq);
        }
        other => panic!("expected a conflict, got {other:?}"),
    }
    let lost = f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .unwrap();
    assert_eq!(lost.content, "A2");

    // An older edit from a stale base loses the name but is kept.
    match put("C", 50, "dev-c", Some(first)) {
        PutOutcome::Conflict { loser_name, .. } => assert_eq!(loser_name, "notes.md.conflict"),
        other => panic!("expected a conflict, got {other:?}"),
    }
    let won = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    assert_eq!(won.content, "B");
    let lost = f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .unwrap();
    assert_eq!(lost.content, "C");

    // A tie on edited_at goes to the higher device id, either way round.
    put("D", 300, "dev-m", Some(won.seq));
    let cur = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    put("E", 300, "dev-a", Some(first));
    let won = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    assert_eq!(won.content, "D", "dev-m > dev-a");
    put("F", 300, "dev-z", Some(cur.seq - 1));
    let won = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    assert_eq!(won.content, "F", "dev-z > dev-m");

    // The lesson reports the conflict; it can be read and dismissed.
    let (_, lesson) = s.get("/api/lessons/mem/03-notes").await;
    assert_eq!(lesson["conflicts"], json!(["notes.md"]), "{lesson}");
    let (status, v) = s.get(&format!("{NOTES}.conflict")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "D");
    assert_eq!(
        s.delete(NOTES).await,
        StatusCode::FORBIDDEN,
        "only a .conflict is dismissed"
    );
    assert_eq!(
        s.delete(&format!("{NOTES}.conflict")).await,
        StatusCode::NO_CONTENT
    );
    let (_, lesson) = s.get("/api/lessons/mem/03-notes").await;
    assert_eq!(lesson["conflicts"], json!([]));
    assert_eq!(
        s.delete(&format!("{NOTES}.conflict")).await,
        StatusCode::NOT_FOUND
    );
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "F", "dismissing keeps the file itself");
}

#[tokio::test]
async fn identical_content_is_unchanged_not_conflict() {
    let s = Server::new();
    let f = s.files();
    let u = &s.user_id;
    let PutOutcome::Stored { seq } = f
        .put(
            u, "mem", "03-notes", 1, "notes.md", "same", 100, "dev-a", None,
        )
        .unwrap()
    else {
        panic!("stored")
    };
    // Another device, no base, the same text: nothing to keep twice.
    let out = f
        .put(
            u, "mem", "03-notes", 1, "notes.md", "same", 200, "dev-b", None,
        )
        .unwrap();
    assert_eq!(out, PutOutcome::Unchanged);
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "same",
            300,
            "dev-b",
            Some(seq - 1),
        )
        .unwrap();
    assert_eq!(out, PutOutcome::Unchanged);
    assert!(f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .is_none());
    assert_eq!(
        f.get(u, "mem", "03-notes", 1, "notes.md")
            .unwrap()
            .unwrap()
            .seq,
        seq
    );
    assert_eq!(
        f.since(u, seq).unwrap().len(),
        0,
        "no new seq for an unchanged write"
    );
}

#[tokio::test]
async fn seq_cursor_returns_only_newer() {
    let s = Server::new();
    let f = s.files();
    let u = &s.user_id;
    let mut seqs = vec![];
    for (name, content) in [("notes.md", "1"), ("answer.txt", "2"), ("notes.md", "3")] {
        match f
            .put(u, "mem", "03-notes", 1, name, content, 100, "dev-a", None)
            .unwrap()
        {
            PutOutcome::Stored { seq } => seqs.push(seq),
            // The second notes.md write has no base, so it conflicts.
            PutOutcome::Conflict { winner_seq, .. } => seqs.push(winner_seq),
            PutOutcome::Unchanged => panic!("unchanged"),
        }
    }
    // Someone else's writes share no cursor and never show.
    f.put(
        "other-user",
        "mem",
        "03-notes",
        1,
        "notes.md",
        "x",
        100,
        "dev-x",
        None,
    )
    .unwrap();

    let all = f.since(u, 0).unwrap();
    let got: Vec<i64> = all.iter().map(|w| w.seq).collect();
    let mut sorted = got.clone();
    sorted.sort();
    assert_eq!(got, sorted, "ascending by seq");
    assert!(all.iter().all(|w| w.user_id == *u));
    assert_eq!(got.windows(2).filter(|w| w[0] == w[1]).count(), 0);

    let after_first = f.since(u, seqs[0]).unwrap();
    assert!(after_first.iter().all(|w| w.seq > seqs[0]));
    assert!(after_first.iter().any(|w| w.name == "answer.txt"));
    let last = *got.last().unwrap();
    assert!(f.since(u, last).unwrap().is_empty());
}

#[tokio::test]
async fn file_size_and_name_limits() {
    let s = Server::new();
    let (status, v) = s
        .json("PUT", NOTES, json!({"content": "x".repeat(256 * KB + 1)}))
        .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{v}");
    let (status, v) = s
        .json("PUT", NOTES, json!({"content": "x".repeat(256 * KB)}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    for (path, why) in [
        ("/api/lessons/mem/03-notes/files/other.md", "not editable"),
        (
            "/api/lessons/mem/03-notes/files/answers.toml",
            "the answers endpoint's file",
        ),
        (
            "/api/lessons/mem/02-answers/files/answer.txt",
            "an answers lesson has boxes",
        ),
        ("/api/lessons/mem/03-notes/files/../notes.md", "a path"),
    ] {
        let (status, v) = s.json("PUT", path, json!({"content": "x"})).await;
        assert!(
            status == StatusCode::FORBIDDEN || status == StatusCode::NOT_FOUND,
            "{path} ({why}): {status} {v}"
        );
    }
    let (status, v) = s
        .json(
            "PUT",
            "/api/lessons/mem/01-answer/files/answer.txt",
            json!({"content": "hello"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    // 2 MB per lesson, conflict copies included.
    let f = s.files();
    let big = "y".repeat(256 * KB);
    for n in 0..8 {
        let out = f.put(
            &s.user_id,
            "mem",
            "01-answer",
            7,
            &format!("f{n}"),
            &big,
            1,
            "d",
            None,
        );
        assert!(
            matches!(out, Ok(PutOutcome::Stored { .. })),
            "file {n}: {out:?}"
        );
    }
    let out = f.put(&s.user_id, "mem", "01-answer", 7, "f8", "z", 1, "d", None);
    assert!(matches!(out, Err(FileError::TooLarge(_))), "{out:?}");
    // Replacing a file counts its new size, not both.
    let base = f
        .get(&s.user_id, "mem", "01-answer", 7, "f0")
        .unwrap()
        .unwrap()
        .seq;
    let out = f.put(
        &s.user_id,
        "mem",
        "01-answer",
        7,
        "f0",
        "small",
        2,
        "d",
        Some(base),
    );
    assert!(matches!(out, Ok(PutOutcome::Stored { .. })), "{out:?}");
    assert!(!s.data.path().join("work").exists());
}

#[tokio::test]
async fn answer_draft_round_trips_through_store() {
    let s = Server::new();
    let answers = "/api/lessons/mem/02-answers/answers";
    let (_, v) = s.get(answers).await;
    assert_eq!(v["answers"], json!([]));
    let (status, v) = s
        .json("PUT", answers, json!({"answers": ["one", "two"]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = s.get(answers).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["answers"], json!(["one", "two"]));
    assert_eq!(v["problem"], Value::Null);

    // Check with no body uses the stored draft.
    let check = |key: &str| format!("/api/lessons/mem/{key}/check");
    let (status, v) = s.json("POST", &check("02-answers"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");

    // A single answer: nothing stored yet fails; a checked answer is kept.
    let (_, v) = s.json("POST", &check("01-answer"), json!({})).await;
    assert_eq!(v["passed"], false, "{v}");
    let (_, v) = s
        .json("POST", &check("01-answer"), json!({"answer": "hello"}))
        .await;
    assert_eq!(v["passed"], true, "{v}");
    let (_, v) = s.json("POST", &check("01-answer"), json!({})).await;
    assert_eq!(v["passed"], true, "the stored answer is checked: {v}");
    let (_, v) = s.get("/api/lessons/mem/01-answer/files/answer.txt").await;
    assert_eq!(v["content"], "hello");

    // Answers in the body are saved before they are checked.
    s.json(
        "POST",
        &check("02-answers"),
        json!({"answers": ["one", "nope"]}),
    )
    .await;
    let (_, v) = s.get(answers).await;
    assert_eq!(v["answers"], json!(["one", "nope"]));

    // Reset puts the starter back.
    s.json("POST", "/api/lessons/mem/02-answers/reset", json!({}))
        .await;
    let (_, v) = s.get(answers).await;
    assert_eq!(v["answers"], json!([]));
    assert!(!s.data.path().join("work").exists());
}

#[tokio::test]
async fn prefs_validate_and_round_trip() {
    let s = Server::new();
    let (status, v) = s.get("/api/prefs").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v,
        json!({"game": null, "editor_font_px": null, "reduced_motion": null})
    );

    let want = json!({"game": false, "editor_font_px": 16, "reduced_motion": true});
    let (status, v) = s.json("PUT", "/api/prefs", want.clone()).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(v, want);

    for bad in [
        json!({"editor_font_px": 11}),
        json!({"editor_font_px": 25}),
        json!({"editor_font_px": 300}),
        json!({"colour": "red"}),
        json!({"game": "no"}),
    ] {
        let (status, v) = s.json("PUT", "/api/prefs", bad.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {v}");
        assert!(v["error"].is_string(), "{v}");
    }
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(v, want, "a refused change keeps the old preferences");

    // A partial body clears what it leaves out: PUT replaces.
    s.json("PUT", "/api/prefs", json!({"editor_font_px": 24}))
        .await;
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(
        v,
        json!({"game": null, "editor_font_px": 24, "reduced_motion": null})
    );
}

#[tokio::test]
async fn prefs_game_false_hides_xp_in_progress_api() {
    let s = Server::new();
    let (_, v) = s
        .json(
            "POST",
            "/api/lessons/mem/01-answer/check",
            json!({"answer": "hello"}),
        )
        .await;
    assert_eq!(v["passed"], true, "{v}");
    let (_, p) = s.get("/api/progress").await;
    assert!(p["xp"].as_u64().unwrap() > 0, "{p}");
    assert_eq!(p["game"], true);

    s.json("PUT", "/api/prefs", json!({"game": false})).await;
    let (status, p) = s.get("/api/progress").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(p["game"], false, "{p}");
    for key in ["xp", "level", "level_floor", "next_level_at"] {
        assert!(p.get(key).is_none(), "{key} still shown: {p}");
    }
    assert!(
        p["recent"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r.get("xp").is_none()),
        "{p}"
    );
    // Everything else is still there.
    assert!(p["mastery"].is_object() && p["modules"].is_array(), "{p}");
    let (_, l) = s.get("/api/lessons/mem/01-answer").await;
    assert_eq!(l["xp"], Value::Null, "{l}");

    s.json("PUT", "/api/prefs", json!({"game": true})).await;
    let (_, p) = s.get("/api/progress").await;
    assert!(p["xp"].as_u64().unwrap() > 0, "{p}");
}

#[tokio::test]
async fn server_never_writes_work_dir() {
    let s = Server::new();
    for (key, check, file) in [
        ("01-answer", json!({"answer": "hello"}), "answer.txt"),
        (
            "02-answers",
            json!({"answers": ["one", "two"]}),
            "answer.txt",
        ),
    ] {
        let base = format!("/api/lessons/mem/{key}");
        let (status, v) = s.json("POST", &format!("{base}/check"), check).await;
        assert_eq!(status, StatusCode::OK, "{key} check: {v}");
        let answers = s
            .json(
                "PUT",
                &format!("{base}/answers"),
                json!({"answers": ["one"]}),
            )
            .await;
        let read = s.get(&format!("{base}/answers")).await;
        if key == "02-answers" {
            assert_eq!(answers.0, StatusCode::OK, "{key}: {}", answers.1);
            assert_eq!(read.1["answers"], json!(["one"]));
        } else {
            // A single-answer lesson has no boxes.
            assert_eq!(answers.0, StatusCode::NOT_FOUND);
            assert_eq!(read.0, StatusCode::NOT_FOUND);
        }
        let (status, _) = s.json("POST", &format!("{base}/reset"), json!({})).await;
        assert_eq!(status, StatusCode::OK, "{key} reset");
        let put = s
            .json(
                "PUT",
                &format!("{base}/files/{file}"),
                json!({"content": "hi"}),
            )
            .await;
        let got = s.get(&format!("{base}/files/{file}")).await;
        if key == "01-answer" {
            assert_eq!(put.0, StatusCode::OK, "{key}: {}", put.1);
            assert_eq!(got.1["content"], "hi");
        } else {
            assert_eq!(put.0, StatusCode::FORBIDDEN, "{key}: {}", put.1);
            assert_eq!(got.0, StatusCode::FORBIDDEN, "{key}: {}", got.1);
        }
    }
    // The editable lesson too.
    s.json("PUT", NOTES, json!({"content": "n"})).await;
    s.get(NOTES).await;
    s.json("POST", "/api/lessons/mem/03-notes/reset", json!({}))
        .await;
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "# Notes\n", "reset brings the starter back");
    assert!(!s.data.path().join("work").exists());
}
