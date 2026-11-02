//! Phase 13: Terry avatars (Avatars_Design sections 2 to 5), through the
//! local app's API: the list on `/api/progress`, choosing one through
//! `/api/prefs` (locked and unknown ids refused), `new_avatars` on the
//! pass that unlocks one, and the game layer turned off. The level rules'
//! boundaries are unit tests in `src/avatars.rs`; the visible-courses rule
//! is in `tests/course_visibility.rs`.

use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::avatars::Standing;
use trainer::module::load_modules;
use trainer::theme::ThemeStore;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";

struct Local {
    app: Router,
    state: AppState,
    who: String,
    _data: tempfile::TempDir,
    _modules: Option<tempfile::TempDir>,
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

/// The `mini` course with copies of its lessons added: `03-hello2` to
/// `05-hello4` (answers, 20 XP each) and `06-file2`, `07-file3` (projects,
/// 150 XP each), 530 XP in all.
fn big_mini() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mini = dir.path().join("mini");
    copy_dir(Path::new("tests/fixtures/mini"), &mini);
    let ch = mini.join("01-basics");
    let sol = mini.join("solutions/01-basics");
    for (from, to) in [
        ("01-hello", "03-hello2"),
        ("01-hello", "04-hello3"),
        ("01-hello", "05-hello4"),
        ("02-file", "06-file2"),
        ("02-file", "07-file3"),
    ] {
        copy_dir(&ch.join(from), &ch.join(to));
        copy_dir(&sol.join(from), &sol.join(to));
    }
    dir
}

impl Local {
    /// A local app with the `mini` course (two lessons) and one profile.
    fn new() -> Self {
        Self::from(Path::new("tests/fixtures"), None)
    }

    /// A local app with [`big_mini`] and one profile.
    fn big() -> Self {
        let modules = big_mini();
        let path = modules.path().to_path_buf();
        Self::from(&path, Some(modules))
    }

    fn from(dir: &Path, keep: Option<tempfile::TempDir>) -> Self {
        let data = tempfile::tempdir().unwrap();
        let (modules, errors) = load_modules(dir);
        assert!(errors.is_empty(), "{errors:?}");
        let modules = Arc::new(SharedModules::new(modules, errors));
        let state = AppState::local(modules, data.path(), 4747, None).unwrap();
        let who = state.store.create_learner("Alex").unwrap().id;
        Local {
            app: app(state.clone()),
            state,
            who,
            _data: data,
            _modules: keep,
        }
    }

    /// Passes the answer lesson `mini/<key>`; the check's reply.
    async fn pass_answer(&self, key: &str) -> Value {
        let (status, v) = self
            .call(
                "POST",
                &format!("/api/lessons/mini/{key}/check"),
                Some(json!({"answer": "hello"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], true, "{v}");
        v
    }

    /// Passes the project lesson `mini/<key>`; the check's reply.
    async fn pass_project(&self, key: &str) -> Value {
        let (status, v) = self
            .call(
                "PUT",
                &format!("/api/lessons/mini/{key}/files/notes.txt"),
                Some(json!({"content": "done\n"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        let (status, v) = self
            .call(
                "POST",
                &format!("/api/lessons/mini/{key}/check"),
                Some(json!({})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], true, "{v}");
        v
    }

    /// The standing worked out both ways from the stored history: from
    /// the events ([`Standing::of`], the check's way) and from the
    /// progress summary ([`Standing::from_parts`], `/api/progress`'s way).
    fn standings(&self) -> (Standing, Standing) {
        let events = self.state.store.events_for(&self.who).unwrap();
        let set = self.state.modules.snapshot();
        let summary = trainer::game::summarise(&events, &set.modules, 0, 0);
        let parts = Standing::from_parts(summary.xp, summary.modules.iter().map(|m| m.complete));
        (Standing::of(&events, &set.modules), parts)
    }

    /// Activates a copy of the arcade theme without the game layer.
    fn theme_without_game(&self) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let arcade = std::fs::read_to_string(root.join("themes/arcade/theme.toml")).unwrap();
        assert!(arcade.contains("game = true"));
        let quiet = arcade.replacen("game = true", "game = false", 1);
        let store = ThemeStore::new(&self.state.data_dir);
        store.save("quiet", &quiet).unwrap();
        store.set_active("quiet").unwrap();
        assert!(!store.active().game);
    }

    async fn call(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{PROFILE_COOKIE}={}", self.who));
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn progress(&self) -> Value {
        let (status, v) = self.call("GET", "/api/progress", None).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    async fn save(&self, prefs: Value) -> (StatusCode, Value) {
        self.call("PUT", "/api/prefs", Some(prefs)).await
    }

    /// Passes `mini/01-hello` (an answer lesson); the check's reply.
    async fn pass_hello(&self) -> Value {
        let (status, v) = self
            .call(
                "POST",
                "/api/lessons/mini/01-hello/check",
                Some(json!({"answer": "hello"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], true, "{v}");
        v
    }

    /// Passes `mini/02-file` (an editor lesson); the check's reply.
    async fn pass_file(&self) -> Value {
        let (status, v) = self
            .call(
                "PUT",
                "/api/lessons/mini/02-file/files/notes.txt",
                Some(json!({"content": "done\n"})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        let (status, v) = self
            .call("POST", "/api/lessons/mini/02-file/check", Some(json!({})))
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], true, "{v}");
        v
    }

    /// Stores `prefs` as the profile's, past the save handler's checks.
    fn store_prefs(&self, prefs: Value) {
        let sync = self.state.sync.as_ref().unwrap().sync_store();
        sync.set_prefs(&self.who, &prefs, 1).unwrap();
    }
}

fn ids(avatars: &Value) -> Vec<&str> {
    avatars
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["id"].as_str().unwrap())
        .collect()
}

fn entry<'a>(avatars: &'a Value, id: &str) -> &'a Value {
    avatars
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == id)
        .unwrap_or_else(|| panic!("{id} in {avatars}"))
}

#[tokio::test]
async fn progress_lists_every_avatar_with_its_rule() {
    let local = Local::new();
    let p = local.progress().await;
    assert_eq!(p["avatar"], "terry");
    assert_eq!(
        ids(&p["avatars"]),
        ["terry", "teacher", "scientist", "detective", "terrydactyl"]
    );
    assert_eq!(
        entry(&p["avatars"], "terry"),
        &json!({"id": "terry", "name": "Terry", "unlocked": true, "rule": "Yours from the start"})
    );
    assert_eq!(
        entry(&p["avatars"], "teacher"),
        &json!({"id": "teacher", "name": "Teacher Terry", "unlocked": false, "rule": "Reach level 3"})
    );
    assert_eq!(entry(&p["avatars"], "scientist")["rule"], "Reach level 5");
    assert_eq!(
        entry(&p["avatars"], "detective")["rule"],
        "Finish a whole course"
    );
    assert_eq!(entry(&p["avatars"], "terrydactyl")["rule"], "Reach level 8");
}

#[tokio::test]
async fn finishing_a_course_unlocks_the_detective_once() {
    let local = Local::new();
    // One lesson short of the whole course: nothing new.
    let v = local.pass_hello().await;
    assert!(v.get("new_avatars").is_none(), "{v}");
    assert_eq!(
        entry(&local.progress().await["avatars"], "detective")["unlocked"],
        false
    );
    // The pass that finishes it says so.
    let v = local.pass_file().await;
    assert_eq!(
        v["new_avatars"],
        json!([{"id": "detective", "name": "Detective Terry"}]),
        "{v}"
    );
    assert_eq!(
        entry(&local.progress().await["avatars"], "detective")["unlocked"],
        true
    );
    // Passing again crosses nothing.
    let v = local.pass_hello().await;
    assert!(v.get("new_avatars").is_none(), "{v}");
    let v = local.pass_file().await;
    assert!(v.get("new_avatars").is_none(), "{v}");
}

#[tokio::test]
async fn reaching_level_3_unlocks_the_teacher_once() {
    let local = Local::big();
    // 450 XP: level 2.
    for key in ["02-file", "06-file2", "07-file3"] {
        let v = local.pass_project(key).await;
        assert!(v.get("new_avatars").is_none(), "{key}: {v}");
    }
    // 470 and 490: still level 2.
    for key in ["01-hello", "03-hello2"] {
        let v = local.pass_answer(key).await;
        assert!(v.get("new_avatars").is_none(), "{key}: {v}");
    }
    // 510 crosses 500, level 3: the teacher, alone.
    let v = local.pass_answer("04-hello3").await;
    assert_eq!(
        v["new_avatars"],
        json!([{"id": "teacher", "name": "Teacher Terry"}]),
        "{v}"
    );
    let p = local.progress().await;
    assert_eq!(p["level"], 3);
    assert_eq!(entry(&p["avatars"], "teacher")["unlocked"], true);
    // The last lesson finishes the course: the detective, never the teacher again.
    let v = local.pass_answer("05-hello4").await;
    assert_eq!(
        v["new_avatars"],
        json!([{"id": "detective", "name": "Detective Terry"}]),
        "{v}"
    );
    let v = local.pass_answer("04-hello3").await;
    assert!(v.get("new_avatars").is_none(), "{v}");
}

/// The check's standing (from the events) and `/api/progress`'s (from
/// the summary) agree after every pass, so the two can't drift.
#[tokio::test]
async fn the_check_and_progress_work_out_the_same_standing() {
    let local = Local::big();
    let (of, parts) = local.standings();
    assert_eq!(of, parts);
    for key in [
        "01-hello",
        "02-file",
        "03-hello2",
        "06-file2",
        "07-file3",
        "04-hello3",
        "05-hello4",
    ] {
        if key.contains("file") {
            local.pass_project(key).await;
        } else {
            local.pass_answer(key).await;
        }
        let (of, parts) = local.standings();
        assert_eq!(of, parts, "after {key}");
    }
    assert_eq!(of_xp(&local), 530);
    assert!(local.standings().0.finished_course);
}

fn of_xp(local: &Local) -> u32 {
    local.standings().0.xp
}

/// A pass's standing worked out from the one before it
/// ([`Standing::after_pass`]) is the one worked out afresh.
#[test]
fn after_pass_agrees_with_a_fresh_standing() {
    let mini = trainer::module::load_module(Path::new("tests/fixtures/mini")).unwrap();
    let done = |keys: &[&str]| -> HashSet<String> { keys.iter().map(|k| k.to_string()).collect() };
    let before = Standing::from_parts(450, [false]);
    assert_eq!(
        before.after_pass(20, &mini, &done(&["01-hello"])),
        Standing::from_parts(470, [false])
    );
    // Finishing the course.
    assert!(
        before
            .after_pass(0, &mini, &done(&["01-hello", "02-file"]))
            .finished_course
    );
    // A course already finished stays finished.
    let finished = Standing::from_parts(10, [true]);
    assert!(finished.after_pass(0, &mini, &done(&[])).finished_course);
    assert!(
        !Standing::default()
            .after_pass(0, &mini, &done(&[]))
            .finished_course
    );
}

#[tokio::test]
async fn a_theme_without_the_game_layer_hides_the_unlocks() {
    let local = Local::new();
    local.theme_without_game();
    local.pass_hello().await;
    // The pass that finishes the course announces nothing.
    let v = local.pass_file().await;
    assert!(v.get("new_avatars").is_none(), "{v}");
    let p = local.progress().await;
    // Only the unlocked ones, and no rules.
    assert_eq!(
        p["avatars"],
        json!([
            {"id": "terry", "name": "Terry", "unlocked": true},
            {"id": "detective", "name": "Detective Terry", "unlocked": true},
        ])
    );
    assert_eq!(p["avatar"], "terry");
}

#[tokio::test]
async fn choosing_an_avatar_checks_it_is_unlocked() {
    let local = Local::new();
    let (status, v) = local.save(json!({"avatar": "detective"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(
        v["error"],
        "Detective Terry unlocks when you finish a whole course."
    );
    let (status, v) = local.save(json!({"avatar": "teacher"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], "Teacher Terry unlocks at level 3.");
    let (status, v) = local.save(json!({"avatar": "rex"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(v["error"], "That isn't one of the avatars.");
    let (status, v) = local.save(json!({"avatar": 3})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    // Nothing was stored.
    let (_, prefs) = local.call("GET", "/api/prefs", None).await;
    assert_eq!(prefs["avatar"], Value::Null);

    // Terry may always be chosen.
    let (status, v) = local.save(json!({"avatar": "terry"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["avatar"], "terry");

    local.pass_hello().await;
    local.pass_file().await;
    let (status, v) = local.save(json!({"avatar": "detective"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["avatar"], "detective");
    assert_eq!(local.progress().await["avatar"], "detective");

    // A null goes back to Terry.
    let (status, v) = local.save(json!({"avatar": null})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["avatar"], Value::Null);
    assert_eq!(local.progress().await["avatar"], "terry");
}

#[tokio::test]
async fn a_chosen_avatar_stays_when_it_reads_locked() {
    let local = Local::new();
    // Chosen when it was unlocked; the events that unlocked it are gone.
    local.store_prefs(json!({"avatar": "scientist"}));
    let p = local.progress().await;
    assert_eq!(p["avatar"], "scientist");
    assert_eq!(entry(&p["avatars"], "scientist")["unlocked"], false);
    // The preferences card saves every key: saving it again is fine.
    let (status, v) = local
        .save(json!({"avatar": "scientist", "reduced_motion": true}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // An older page's save, without the key, keeps it.
    let (status, v) = local
        .save(json!({"game": null, "editor_font_px": 16, "reduced_motion": null}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["avatar"], "scientist");
    // A later app's avatar shows as Terry, and is kept.
    local.store_prefs(json!({"avatar": "brontosaurus"}));
    assert_eq!(local.progress().await["avatar"], "terry");
    let (status, v) = local.save(json!({"editor_font_px": 18})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["avatar"], "brontosaurus");
}

#[tokio::test]
async fn game_off_keeps_the_avatar_and_hides_the_unlocks() {
    let local = Local::new();
    local.pass_hello().await;
    let (status, _) = local.save(json!({"game": false})).await;
    assert_eq!(status, StatusCode::OK);
    // The pass that finishes the course announces nothing.
    let v = local.pass_file().await;
    assert!(v.get("new_avatars").is_none(), "{v}");
    assert!(v.get("xp_awarded").is_none(), "{v}");
    let p = local.progress().await;
    assert_eq!(p["game"], false);
    assert_eq!(p["avatar"], "terry");
    // Only the unlocked ones, and no rules.
    assert_eq!(
        p["avatars"],
        json!([
            {"id": "terry", "name": "Terry", "unlocked": true},
            {"id": "detective", "name": "Detective Terry", "unlocked": true},
        ])
    );
    // The picker still works.
    let (status, v) = local.save(json!({"avatar": "detective"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(local.progress().await["avatar"], "detective");
}

#[test]
fn older_apps_keep_the_avatar_key_and_never_see_it() {
    use trainer::accounts::prefs::{for_client, merge, LEGACY_KEYS};
    let stored = json!({"avatar": "teacher", "game": true}).to_string();
    // A 0.9 app's save carries only the keys it knows: the avatar stays.
    let old_save = json!({"game": false, "editor_font_px": 16, "reduced_motion": null});
    let (merged, prefs) = merge(Some(&stored), old_save.as_object().unwrap()).unwrap();
    assert_eq!(merged["avatar"], "teacher");
    assert_eq!(prefs.avatar.as_deref(), Some("teacher"));
    // And it is never sent the key; 0.10 and later are.
    assert!(!LEGACY_KEYS.contains(&"avatar"));
    assert!(!for_client(merged.clone(), false).contains_key("avatar"));
    assert_eq!(for_client(merged, true)["avatar"], "teacher");
}

#[test]
fn a_stored_avatar_of_the_wrong_type_is_dropped_not_fatal() {
    use trainer::accounts::prefs::{check, merge, Prefs};
    // Before 0.12.0 `avatar` was an unknown key, kept with any value.
    let stored = json!({"avatar": 7, "game": false}).to_string();
    let read: Prefs = serde_json::from_str(&stored).unwrap();
    assert_eq!(read.avatar, None);
    let (merged, prefs) = merge(
        Some(&stored),
        json!({"editor_font_px": 14}).as_object().unwrap(),
    )
    .unwrap();
    assert!(!merged.contains_key("avatar"), "{merged:?}");
    assert_eq!(prefs.game, Some(false));
    // A save of the wrong type is still refused.
    assert!(check(&json!({"avatar": 7})).is_err());
    assert!(check(&json!({"avatar": ["terry"]})).is_err());
    assert!(check(&json!({"avatar": null})).is_ok());
}

/// The served art is the brand source, byte for byte (design section 6):
/// `docs/brand/avatars/terry-<id>.svg` is what `make_avatars.py` writes,
/// `web/avatars/<id>.svg` the copy the page shows. One for every avatar
/// and nothing else.
#[test]
fn served_art_matches_the_brand_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut served: Vec<String> = std::fs::read_dir(root.join("web/avatars"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    served.sort();
    let mut want: Vec<String> = trainer::avatars::AVATARS
        .iter()
        .map(|a| format!("{}.svg", a.id))
        .collect();
    want.sort();
    assert_eq!(served, want);
    for a in trainer::avatars::AVATARS {
        let copy = std::fs::read(root.join(format!("web/avatars/{}.svg", a.id))).unwrap();
        let source =
            std::fs::read(root.join(format!("docs/brand/avatars/terry-{}.svg", a.id))).unwrap();
        assert!(
            copy == source,
            "web/avatars/{}.svg differs from its source",
            a.id
        );
    }
}

/// Nothing in the art reaches outside the file or runs: no script, no
/// event handler, no link or reference but the file's own `#id`s, no
/// embedded image or style sheet. Each keeps its accessible name.
#[test]
fn served_art_is_self_contained() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let url = regex::Regex::new(r"url\(([^)]*)\)").unwrap();
    let handler = regex::Regex::new(r"(?i)\son[a-z]+\s*=").unwrap();
    for a in trainer::avatars::AVATARS {
        let path = root.join(format!("web/avatars/{}.svg", a.id));
        let text = std::fs::read_to_string(&path).unwrap();
        let lower = text.to_lowercase();
        for banned in [
            "<script",
            "href",
            "<image",
            "<foreignobject",
            "<style",
            "@import",
            "javascript:",
            "<!entity",
        ] {
            assert!(!lower.contains(banned), "{}: {banned}", a.id);
        }
        assert!(!handler.is_match(&text), "{}: an event handler", a.id);
        for c in url.captures_iter(&text) {
            assert!(c[1].starts_with('#'), "{}: url({})", a.id, &c[1]);
        }
        assert!(text.contains(r#"role="img""#), "{}", a.id);
        assert!(text.contains("aria-label=\"Terry avatar: "), "{}", a.id);
    }
}

#[tokio::test]
async fn the_art_is_served_as_svg() {
    let local = Local::new();
    let req = Request::get("/avatars/teacher.svg")
        .header("host", HOST)
        .body(Body::empty())
        .unwrap();
    let res = local.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["content-type"], "image/svg+xml");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(b"<svg"), "{:?}", &bytes[..20]);
}
