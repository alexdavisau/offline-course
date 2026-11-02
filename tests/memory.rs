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
use trainer::accounts::files::{FileError, FileStore, PutOutcome, WorkFile};
use trainer::accounts::{ManualClock, UserRole};
use trainer::module::load_modules;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const KB: usize = 1024;

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

/// A plausible device `edited_at`: `n` seconds into a window that ended
/// a few hours ago.
/// Fixed once per run, so equal offsets are equal times (the tie tests).
fn at(n: i64) -> i64 {
    static START: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    START.get_or_init(|| now() - 10_000) + n
}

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
            modules_dir: Some(modules.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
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
    let PutOutcome::Stored { seq: first } = put("A", at(100), "dev-a", None) else {
        panic!("first write is stored")
    };
    // Same base: a plain update.
    let PutOutcome::Stored { seq: second } = put("A2", at(110), "dev-a", Some(first)) else {
        panic!("a write on the current base is stored")
    };
    assert!(second > first);

    // Device B edited from the first base, later: it wins the name, and
    // A's version is kept as the conflict copy.
    match put("B", at(200), "dev-b", Some(first)) {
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
    match put("C", at(50), "dev-c", Some(first)) {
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
    put("D", at(300), "dev-m", Some(won.seq));
    let cur = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    put("E", at(300), "dev-a", Some(first));
    let won = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    assert_eq!(won.content, "D", "dev-m > dev-a");
    put("F", at(300), "dev-z", Some(cur.seq - 1));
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
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "same",
            at(100),
            "dev-a",
            None,
        )
        .unwrap()
    else {
        panic!("stored")
    };
    // Another device, no base, the same text: nothing to keep twice.
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "same",
            at(200),
            "dev-b",
            None,
        )
        .unwrap();
    assert_eq!(out, PutOutcome::Unchanged { seq });
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "same",
            at(300),
            "dev-b",
            Some(seq - 1),
        )
        .unwrap();
    assert_eq!(out, PutOutcome::Unchanged { seq });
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
        f.since(u, seq, 1000).unwrap().len(),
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
            .put(
                u,
                "mem",
                "03-notes",
                1,
                name,
                content,
                at(100),
                "dev-a",
                None,
            )
            .unwrap()
        {
            PutOutcome::Stored { seq } => seqs.push(seq),
            // The second notes.md write has no base, so it conflicts.
            PutOutcome::Conflict { winner_seq, .. } => seqs.push(winner_seq),
            PutOutcome::Unchanged { .. } => panic!("unchanged"),
            PutOutcome::Deleted { .. } => panic!("deleted"),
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
        at(100),
        "dev-x",
        None,
    )
    .unwrap();

    let all = f.since(u, 0, 1000).unwrap();
    let got: Vec<i64> = all.iter().map(|w| w.seq).collect();
    let mut sorted = got.clone();
    sorted.sort();
    assert_eq!(got, sorted, "ascending by seq");
    assert!(all.iter().all(|w| w.user_id == *u));
    assert_eq!(got.windows(2).filter(|w| w[0] == w[1]).count(), 0);

    let after_first = f.since(u, seqs[0], 1000).unwrap();
    assert!(after_first.iter().all(|w| w.seq > seqs[0]));
    assert!(after_first.iter().any(|w| w.name == "answer.txt"));
    let last = *got.last().unwrap();
    assert!(f.since(u, last, 1000).unwrap().is_empty());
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
            at(1),
            "d",
            None,
        );
        assert!(
            matches!(out, Ok(PutOutcome::Stored { .. })),
            "file {n}: {out:?}"
        );
    }
    let out = f.put(
        &s.user_id,
        "mem",
        "01-answer",
        7,
        "f8",
        "z",
        at(1),
        "d",
        None,
    );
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
        at(2),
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
        json!({"game": null, "editor_font_px": null, "reduced_motion": null,
               "practice_os": null, "other_computer": false, "avatar": null, "theme": null})
    );

    let saved = json!({"game": false, "editor_font_px": 16, "reduced_motion": true});
    let want = json!({"game": false, "editor_font_px": 16, "reduced_motion": true,
                      "practice_os": null, "other_computer": false, "avatar": null, "theme": null});
    let (status, v) = s.json("PUT", "/api/prefs", saved).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(v, want);

    for bad in [
        json!({"editor_font_px": 11}),
        json!({"editor_font_px": 25}),
        json!({"editor_font_px": 300}),
        json!({"game": "no"}),
        json!({"practice_os": "beos"}),
    ] {
        let (status, v) = s.json("PUT", "/api/prefs", bad.clone()).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {v}");
        assert!(v["error"].is_string(), "{v}");
    }
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(v, want, "a refused change keeps the old preferences");

    // A key this app doesn't know is a later app's: kept, not refused
    // (Plan 10 Task 8), and not part of what this app answers.
    let (status, v) = s.json("PUT", "/api/prefs", json!({"colour": "red"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(v, want);

    // A partial body merges: what it leaves out keeps its value, and a
    // `null` clears one (Plan 10 Task 8; it replaced the whole row before).
    s.json(
        "PUT",
        "/api/prefs",
        json!({"editor_font_px": 24, "game": null}),
    )
    .await;
    let (_, v) = s.get("/api/prefs").await;
    assert_eq!(
        v,
        json!({"game": null, "editor_font_px": 24, "reduced_motion": true,
               "practice_os": null, "other_computer": false, "avatar": null, "theme": null})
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

/// The newest seq the user has, as a device's cursor after a full pull.
fn cursor(f: &FileStore, user: &str) -> i64 {
    f.since(user, 0, 10_000)
        .unwrap()
        .last()
        .map_or(0, |w| w.seq)
}

fn named<'a>(rows: &'a [WorkFile], revision: i64, name: &str) -> Option<&'a WorkFile> {
    rows.iter()
        .find(|w| w.revision == revision && w.name == name)
}

/// Gives notes.md a conflict copy: "laptop" holds the name, "phone" is kept.
fn make_conflict(f: &FileStore, u: &str) {
    f.put(
        u,
        "mem",
        "03-notes",
        1,
        "notes.md",
        "phone",
        at(100),
        "phone",
        None,
    )
    .unwrap();
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "laptop",
            at(200),
            "laptop",
            None,
        )
        .unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
}

#[tokio::test]
async fn device_past_cursor_sees_a_delete() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    make_conflict(f, u);
    let n = cursor(f, u);

    // Dismissing the conflict copy is a change other devices pull.
    assert_eq!(
        s.delete(&format!("{NOTES}.conflict")).await,
        StatusCode::NO_CONTENT
    );
    let pulled = f.since(u, n, 1000).unwrap();
    let gone = named(&pulled, 1, "notes.md.conflict").expect("a tombstone");
    assert!(gone.deleted && gone.content.is_empty(), "{gone:?}");
    assert!(gone.seq > n);
    // Normal reads don't see it.
    assert!(f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .is_none());
    assert!(f
        .list(u, "mem", "03-notes", 1)
        .unwrap()
        .iter()
        .all(|w| !w.deleted));
    let (status, _) = s.get(&format!("{NOTES}.conflict")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, lesson) = s.get("/api/lessons/mem/03-notes").await;
    assert_eq!(lesson["conflicts"], json!([]));

    // A deleted file written again comes back to life.
    assert!(f.delete(u, "mem", "03-notes", 1, "notes.md").unwrap());
    assert!(
        !f.delete(u, "mem", "03-notes", 1, "notes.md").unwrap(),
        "already gone"
    );
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "again",
            at(300),
            "phone",
            None,
        )
        .unwrap();
    assert!(matches!(out, PutOutcome::Stored { .. }), "{out:?}");
    let back = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    assert_eq!((back.content.as_str(), back.deleted), ("again", false));
}

#[tokio::test]
async fn device_past_cursor_sees_a_reset() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    make_conflict(f, u);
    // The lesson moves to revision 2; revision 1's rows are now old.
    s.set_revision("03-notes", 2);
    let (status, v) = s.json("PUT", NOTES, json!({"content": "rev two"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let n = cursor(f, u);

    let (status, _) = s
        .json("POST", "/api/lessons/mem/03-notes/reset", json!({}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let pulled = f.since(u, n, 1000).unwrap();
    let current = named(&pulled, 2, "notes.md").expect("the reset file");
    assert_eq!(
        (current.content.as_str(), current.deleted),
        ("# Notes\n", false)
    );
    for name in ["notes.md", "notes.md.conflict"] {
        let old = named(&pulled, 1, name).unwrap_or_else(|| panic!("revision 1 {name}"));
        assert!(old.deleted, "{old:?}");
    }
    assert!(pulled.iter().all(|w| w.seq > n));
    assert!(
        f.list(u, "mem", "03-notes", 1).unwrap().is_empty(),
        "old revision pruned"
    );
}

#[tokio::test]
async fn device_past_cursor_sees_a_stored_wins_resolution() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    let PutOutcome::Stored { seq: newer } = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "newer",
            at(200),
            "laptop",
            None,
        )
        .unwrap()
    else {
        panic!("stored")
    };
    let n = cursor(f, u);
    assert_eq!(n, newer);
    // An older edit from a device that never saw "newer": the stored one wins.
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "older",
            at(100),
            "phone",
            None,
        )
        .unwrap();
    let PutOutcome::Conflict {
        winner_seq,
        loser_name,
    } = out
    else {
        panic!("{out:?}")
    };
    assert!(winner_seq > n, "the winner is re-stamped");
    let pulled = f.since(u, n, 1000).unwrap();
    let won = named(&pulled, 1, "notes.md").expect("the winner is pulled again");
    assert_eq!((won.content.as_str(), won.seq), ("newer", winner_seq));
    assert_eq!(won.edited_at, at(200), "the winner keeps its own edit time");
    assert_eq!(named(&pulled, 1, &loser_name).unwrap().content, "older");
}

#[test]
fn edited_at_must_be_plausible_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let t: i64 = 1_790_000_000;
    let start = std::time::UNIX_EPOCH + std::time::Duration::from_secs(t as u64);
    let f = FileStore::open(
        &dir.path().join("p.db"),
        Arc::new(ManualClock::new(start)),
        "srv",
    )
    .unwrap();
    let day = 24 * 60 * 60;
    let put = |name: &str, at: i64| f.put("u", "mem", "03-notes", 1, name, "x", at, "dev", None);
    for (why, at) in [
        ("5 minutes and 1 second ahead", t + 301),
        ("milliseconds", t * 1000),
        ("zero", 0),
        ("negative", -5),
        ("400 days and 1 second old", t - 400 * day - 1),
    ] {
        let out = put("notes.md", at);
        assert!(matches!(out, Err(FileError::BadClock)), "{why}: {out:?}");
    }
    assert_eq!(FileError::BadClock.to_string(), "device clock looks wrong");
    for (name, at) in [("a", t + 300), ("b", t - 400 * day), ("c", t)] {
        let out = put(name, at);
        assert!(
            matches!(out, Ok(PutOutcome::Stored { .. })),
            "{name}: {out:?}"
        );
    }
}

#[tokio::test]
async fn old_tab_save_after_newer_edit_keeps_both() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    // The tab opens the starter (no seq), saves, and keeps the seq it got.
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["seq"], Value::Null, "{v}");
    let (_, v) = s
        .json(
            "PUT",
            NOTES,
            json!({"content": "tab one", "base_seq": null}),
        )
        .await;
    let tab_seq = v["seq"].as_i64().expect("a save returns its seq");
    assert_eq!(v["conflict"], Value::Null);
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["seq"], json!(tab_seq));

    // A laptop syncs a newer edit on that same base.
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "laptop",
            now(),
            "laptop",
            Some(tab_seq),
        )
        .unwrap();
    assert!(matches!(out, PutOutcome::Stored { .. }), "{out:?}");

    // The old tab saves again from its stale base: both versions are kept.
    let (status, v) = s
        .json(
            "PUT",
            NOTES,
            json!({"content": "tab two", "base_seq": tab_seq}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["conflict"], "notes.md.conflict", "{v}");
    let name = f.get(u, "mem", "03-notes", 1, "notes.md").unwrap().unwrap();
    let copy = f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .unwrap();
    let mut both = [name.content, copy.content];
    both.sort();
    assert_eq!(both, ["laptop".to_string(), "tab two".to_string()]);
    assert_eq!(v["seq"], json!(name.seq));

    // Answer drafts follow the same rule.
    let answers = "/api/lessons/mem/02-answers/answers";
    let (_, v) = s
        .json(
            "PUT",
            answers,
            json!({"answers": ["one"], "base_seq": null}),
        )
        .await;
    let base = v["seq"].as_i64().unwrap();
    let (_, v) = s.get(answers).await;
    assert_eq!(v["seq"], json!(base));
    f.put(
        u,
        "mem",
        "02-answers",
        1,
        "answers.toml",
        "answers = [\"two\"]\n",
        now(),
        "laptop",
        Some(base),
    )
    .unwrap();
    let (_, v) = s
        .json(
            "PUT",
            answers,
            json!({"answers": ["three"], "base_seq": base}),
        )
        .await;
    assert_eq!(v["conflict"], "answers.toml.conflict", "{v}");
}

#[tokio::test]
async fn only_the_store_makes_conflict_copies() {
    let s = Server::new();
    let (status, v) = s
        .json(
            "PUT",
            &format!("{NOTES}.conflict"),
            json!({"content": "fake"}),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
    let out = s.files().put(
        &s.user_id,
        "mem",
        "03-notes",
        1,
        "notes.md.conflict",
        "x",
        at(1),
        "dev",
        None,
    );
    assert!(matches!(out, Err(FileError::ConflictName(_))), "{out:?}");
}

#[tokio::test]
async fn since_pages_by_limit() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    for (i, name) in ["notes.md", "answer.txt", "other"].iter().enumerate() {
        f.put(
            u,
            "mem",
            "03-notes",
            1,
            name,
            "x",
            at(i as i64),
            "dev",
            None,
        )
        .unwrap();
    }
    let first = f.since(u, 0, 2).unwrap();
    assert_eq!(first.len(), 2);
    let rest = f.since(u, first[1].seq, 2).unwrap();
    assert_eq!(rest.len(), 1, "fewer than the limit: the end");
    assert!(rest[0].seq > first[1].seq);
}

#[test]
fn work_files_without_deleted_column_migrate() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("p.db");
    {
        let conn = rusqlite::Connection::open(&db).unwrap();
        conn.execute_batch(
            "CREATE TABLE work_files (
                 user_id TEXT NOT NULL, module_id TEXT NOT NULL, lesson_key TEXT NOT NULL,
                 revision INTEGER NOT NULL, name TEXT NOT NULL, content TEXT NOT NULL,
                 edited_at INTEGER NOT NULL, device_id TEXT NOT NULL, seq INTEGER NOT NULL,
                 PRIMARY KEY (user_id, module_id, lesson_key, revision, name));
             INSERT INTO work_files VALUES ('u', 'mem', '03-notes', 1, 'notes.md', 'kept', 1, 'd', 1);",
        )
        .unwrap();
    }
    let clock = Arc::new(trainer::accounts::SystemClock);
    let f = FileStore::open(&db, clock.clone(), "srv").unwrap();
    let row = f
        .get("u", "mem", "03-notes", 1, "notes.md")
        .unwrap()
        .unwrap();
    assert_eq!((row.content.as_str(), row.deleted), ("kept", false));
    drop(f);
    // Opening again is a no-op.
    FileStore::open(&db, clock, "srv").unwrap();
}

/// A file the learner deleted (a tombstone, here from another device) is
/// absent everywhere on the server: the editor reads it as empty, as a
/// working copy's missing file reads, never as its starter, and checks and
/// Run get no file at all. A save brings it back.
#[tokio::test]
async fn deleted_file_reads_as_absent_in_the_editor() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    let (status, v) = s.get(NOTES).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "# Notes\n", "the starter, before any edit");

    let (status, _) = s.json("PUT", NOTES, json!({"content": "mine"})).await;
    assert_eq!(status, StatusCode::OK);
    assert!(f.delete(u, "mem", "03-notes", 1, "notes.md").unwrap());
    let (status, v) = s.get(NOTES).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["content"], "", "{v}");
    assert_eq!(v["seq"], Value::Null, "{v}");

    let set = s.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == "mem").unwrap();
    let l = m.lesson("03-notes").unwrap();
    let held = s.state.work.work_files(u, m, l).unwrap();
    assert!(held.is_empty(), "checks and Run see no file: {held:?}");

    // Saving from the page (which read no `seq`) brings it back.
    let (status, v) = s.json("PUT", NOTES, json!({"content": "again"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, v) = s.get(NOTES).await;
    assert_eq!(v["content"], "again", "{v}");
}

// ---- Plan 2f Task 1 (R2): page saves and another device's waiting copy ----

/// A page save (the server's own device id, the time now) of notes.md.
fn page_save(s: &Server, content: &str, base: Option<i64>) -> Result<PutOutcome, FileError> {
    s.files()
        .save(&s.user_id, "mem", "03-notes", 1, "notes.md", content, base)
}

fn notes_row(s: &Server, name: &str) -> WorkFile {
    s.files()
        .get(&s.user_id, "mem", "03-notes", 1, name)
        .unwrap()
        .unwrap()
}

#[tokio::test]
async fn same_device_stale_pair_keeps_the_later_write() {
    let s = Server::new();
    let PutOutcome::Stored { seq: base } = page_save(&s, "start", None).unwrap() else {
        panic!("the first save is stored")
    };
    let out = page_save(&s, "A", Some(base)).unwrap();
    assert!(matches!(out, PutOutcome::Stored { .. }), "{out:?}");
    // The second save of the pair is still at the first's base.
    let out = page_save(&s, "B", Some(base)).unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    assert_eq!(
        notes_row(&s, "notes.md").content,
        "B",
        "the later write holds the name"
    );
    assert_eq!(notes_row(&s, "notes.md.conflict").content, "A");
}

#[tokio::test]
async fn page_conflict_keeps_another_devices_unresolved_copy() {
    let s = Server::new();
    let PutOutcome::Stored { seq: first } = page_save(&s, "page one", None).unwrap() else {
        panic!("the first save is stored")
    };
    // A Mac syncs an older edit made from no base: the page's version holds
    // the name and the Mac's is kept as the copy, waiting to be resolved.
    let out = s
        .files()
        .put(
            &s.user_id,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "mac",
            at(100),
            "mac",
            None,
        )
        .unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    let name = notes_row(&s, "notes.md");
    let copy = notes_row(&s, "notes.md.conflict");
    assert_eq!(
        (name.content.as_str(), copy.content.as_str()),
        ("page one", "mac")
    );

    // The page saves again from its stale base: its loser would replace the
    // Mac's copy, so nothing is written.
    let err = page_save(&s, "page two", Some(first)).unwrap_err();
    assert!(
        matches!(&err, FileError::UnresolvedConflict(n) if n == "notes.md"),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "notes.md has another device's copy waiting: use it or dismiss it first"
    );
    let (name2, copy2) = (
        notes_row(&s, "notes.md"),
        notes_row(&s, "notes.md.conflict"),
    );
    assert_eq!((name2.content, name2.seq), (name.content.clone(), name.seq));
    assert_eq!((copy2.content, copy2.seq), (copy.content.clone(), copy.seq));

    // Through the page's route: 409, naming the copy.
    let (status, v) = s
        .json(
            "PUT",
            NOTES,
            json!({"content": "page three", "base_seq": first}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["unresolved_conflict"], "notes.md.conflict", "{v}");
    assert_eq!(
        v["error"],
        "notes.md has another device's copy waiting: use it or dismiss it first"
    );
    assert_eq!(notes_row(&s, "notes.md.conflict").content, "mac");

    // At the current base it is a plain save, and the copy still waits.
    let (status, v) = s
        .json(
            "PUT",
            NOTES,
            json!({"content": "page four", "base_seq": name.seq}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["conflict"], Value::Null, "{v}");
    assert_eq!(notes_row(&s, "notes.md.conflict").content, "mac");

    // Dismissed: the next stale save goes through the conflict rule again.
    assert_eq!(
        s.delete(&format!("{NOTES}.conflict")).await,
        StatusCode::NO_CONTENT
    );
    let out = page_save(&s, "page five", Some(first)).unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
}

#[tokio::test]
async fn page_conflict_replaces_its_own_superseded_copy() {
    let s = Server::new();
    let PutOutcome::Stored { seq: base } = page_save(&s, "start", None).unwrap() else {
        panic!("the first save is stored")
    };
    page_save(&s, "A", Some(base)).unwrap();
    page_save(&s, "B", Some(base)).unwrap(); // the copy is A, the server's own
    let name = notes_row(&s, "notes.md");
    let copy = notes_row(&s, "notes.md.conflict");
    assert_eq!(copy.device_id, name.device_id, "both are the server's");
    let out = page_save(&s, "C", Some(base)).unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    assert_eq!(notes_row(&s, "notes.md").content, "C");
    assert_eq!(notes_row(&s, "notes.md.conflict").content, "B");
}

#[tokio::test]
async fn sync_push_conflict_rule_unchanged() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    make_conflict(f, u); // "laptop" holds the name, "phone" is the copy
                         // A push from a third device replaces the phone's copy, as before.
    let out = f
        .put(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md",
            "desk",
            at(300),
            "desk",
            None,
        )
        .unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    assert_eq!(notes_row(&s, "notes.md").content, "desk");
    let copy = notes_row(&s, "notes.md.conflict");
    assert_eq!(
        (copy.content.as_str(), copy.device_id.as_str()),
        ("laptop", "laptop")
    );
}

#[tokio::test]
async fn two_pages_same_lesson_lose_nothing() {
    let s = Server::new();
    let PutOutcome::Stored { seq: s0 } = page_save(&s, "start", None).unwrap() else {
        panic!("the first save is stored")
    };
    // Page X saves; page Y (the same server device id) saves from the
    // older base it read.
    let PutOutcome::Stored { seq: x1 } = page_save(&s, "X1", Some(s0)).unwrap() else {
        panic!("X's save is stored")
    };
    let out = page_save(&s, "Y1", Some(s0)).unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    // Y holds the name and X1 is the copy. X typed meanwhile, so its
    // pipeline sends its newest at its stale base, on purpose (D2).
    let out = page_save(&s, "X2", Some(x1)).unwrap();
    assert!(matches!(out, PutOutcome::Conflict { .. }), "{out:?}");
    let mut both = [
        notes_row(&s, "notes.md").content,
        notes_row(&s, "notes.md.conflict").content,
    ];
    both.sort();
    assert_eq!(
        both,
        ["X2".to_string(), "Y1".to_string()],
        "nothing is lost"
    );
}

// ---- Plan 2f Task 1 (R2, re-review 3 N8): Dismiss acts on the copy shown ----

/// A page-vs-page conflict made the copy `A` at `seq`; another one then
/// replaces it with `B` (the server's own device id both times, so the
/// KeepOtherDevices guard allows it). A dismiss of the `A` the page saw is
/// refused, and `B` stays; one at `B`'s `seq` goes.
#[tokio::test]
async fn dismiss_refuses_a_copy_that_changed_since_it_was_shown() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    let PutOutcome::Stored { seq: base } = page_save(&s, "start", None).unwrap() else {
        panic!("the first save is stored")
    };
    page_save(&s, "A", Some(base)).unwrap();
    page_save(&s, "X", Some(base)).unwrap(); // the copy is A
    let shown = notes_row(&s, "notes.md.conflict");
    assert_eq!(shown.content, "A");
    page_save(&s, "B", Some(base)).unwrap(); // the copy is now X, unseen
    let now = notes_row(&s, "notes.md.conflict");
    assert_ne!(now.seq, shown.seq);

    let err = f
        .dismiss(
            u,
            "mem",
            "03-notes",
            1,
            "notes.md.conflict",
            Some(shown.seq),
        )
        .unwrap_err();
    assert!(
        matches!(&err, FileError::CopyChanged(n) if n == "notes.md.conflict"),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "notes.md.conflict changed since it was shown: choose again"
    );
    let kept = notes_row(&s, "notes.md.conflict");
    assert_eq!((kept.content, kept.seq), (now.content.clone(), now.seq));

    // At the seq it holds, it goes; a second dismiss finds nothing.
    assert!(f
        .dismiss(u, "mem", "03-notes", 1, "notes.md.conflict", Some(now.seq))
        .unwrap());
    assert!(!f
        .dismiss(u, "mem", "03-notes", 1, "notes.md.conflict", Some(now.seq))
        .unwrap());
}

/// With no `seen`, dismiss is the plain delete it always was.
#[tokio::test]
async fn dismiss_without_a_seen_seq_deletes_as_before() {
    let s = Server::new();
    let (f, u) = (s.files(), &s.user_id);
    make_conflict(f, u);
    assert!(f
        .dismiss(u, "mem", "03-notes", 1, "notes.md.conflict", None)
        .unwrap());
    assert!(f
        .get(u, "mem", "03-notes", 1, "notes.md.conflict")
        .unwrap()
        .is_none());
}

/// Through the page's route: `DELETE …?seq=` of a replaced copy is 409
/// with the fixed message and `copy_changed`, and keeps it; at its seq it
/// is 204; then 404, as before.
#[tokio::test]
async fn dismiss_route_is_conditional_on_the_seq_shown() {
    let s = Server::new();
    let PutOutcome::Stored { seq: base } = page_save(&s, "start", None).unwrap() else {
        panic!("the first save is stored")
    };
    page_save(&s, "A", Some(base)).unwrap();
    page_save(&s, "X", Some(base)).unwrap();
    let (status, v) = s.get(&format!("{NOTES}.conflict")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let shown = v["seq"].as_i64().expect("the copy's seq");
    page_save(&s, "B", Some(base)).unwrap(); // replaces the copy
    let now = notes_row(&s, "notes.md.conflict");

    let del = |seq: i64| {
        Request::delete(format!("{NOTES}.conflict?seq={seq}"))
            .header("host", HOST)
            .header("origin", ORIGIN)
            .body(Body::empty())
            .unwrap()
    };
    let (status, v) = s.send(del(shown)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(v["copy_changed"], "notes.md.conflict", "{v}");
    assert_eq!(
        v["error"],
        "notes.md.conflict changed since it was shown: choose again"
    );
    assert_eq!(notes_row(&s, "notes.md.conflict").content, now.content);

    let (status, _) = s.send(del(now.seq)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = s.send(del(now.seq)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
