//! Phase 14: completion certificates (Certificates_Design sections 2 to
//! 6). When a course counts as complete (every lesson, or the lessons its
//! `[certificate] complete_when` lists), the wording, the date it was
//! first complete, `GET /api/certificate/{id}` in both states, the flags
//! on `/api/progress` and the course page, and Detective Terry following
//! the same rule. A hidden course's 404 is in `tests/course_visibility.rs`.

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
use trainer::certificate::{self, Progress};
use trainer::game::course_complete;
use trainer::module::{load_module, load_modules, Module};
use trainer::progress::{Event, EventKind};
use trainer::theme::ThemeStore;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, SharedModules};

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";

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

/// A folder holding a copy of the `mini` course (lessons `01-hello` and
/// `02-file`) with `extra` added to its `module.toml`.
fn mini_with(extra: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mini = dir.path().join("mini");
    copy_dir(Path::new("tests/fixtures/mini"), &mini);
    let manifest = mini.join("module.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(&manifest, format!("{text}{extra}")).unwrap();
    dir
}

fn load(extra: &str) -> Module {
    let dir = mini_with(extra);
    load_module(&dir.path().join("mini")).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The diagnostics `extra` in `module.toml` gives, as text.
fn problems(extra: &str) -> Vec<String> {
    let dir = mini_with(extra);
    match load_module(&dir.path().join("mini")) {
        Ok(_) => vec![],
        Err(diags) => diags.iter().map(|d| d.to_string()).collect(),
    }
}

fn pass(key: &str, at: i64, revision: u32) -> Event {
    Event {
        event_id: format!("e-{key}-{at}"),
        learner_id: "l".into(),
        device_id: "d".into(),
        module_id: "mini".into(),
        module_version: "0.1.0".into(),
        lesson_id: format!("mini/{key}"),
        kind: EventKind::Passed,
        detail: json!({"revision": revision}),
        at,
    }
}

/// An event of `kind` on `key` at `at`, recorded against lesson revision
/// `revision` while the module was at `version`.
fn event(kind: EventKind, key: &str, at: i64, revision: u32, version: &str) -> Event {
    Event {
        event_id: format!("e-{key}-{at}-{kind:?}"),
        module_version: version.into(),
        kind,
        ..pass(key, at, revision)
    }
}

/// Revises lesson `lesson` (its folder under `01-basics`) of the copy of
/// `mini` in `root` to revision 2, and the module to `version`, as an
/// author publishing the change does.
fn revise(root: &Path, lesson: &str, version: &str) -> Module {
    let file = root.join("01-basics").join(lesson).join("lesson.md");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replacen("+++\n", "+++\nrevision = 2\n", 1)).unwrap();
    let manifest = root.join("module.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    let text = text.replacen(
        "version = \"0.1.0\"",
        &format!("version = \"{version}\""),
        1,
    );
    std::fs::write(&manifest, text).unwrap();
    load_module(root).unwrap()
}

fn keys(list: &[&str]) -> HashSet<String> {
    list.iter().map(|s| s.to_string()).collect()
}

// ---------- module.toml ----------

#[test]
fn the_certificate_table_is_read() {
    let m = load("\n[certificate]\nphrase = \"solved\"\ncomplete_when = [\"02-file\"]\n");
    assert_eq!(m.certificate.phrase.as_deref(), Some("solved"));
    assert_eq!(
        m.certificate.complete_when.as_deref(),
        Some(&["02-file".to_string()][..])
    );
    // Without the table: nothing set.
    let plain = load("");
    assert_eq!(plain.certificate.phrase, None);
    assert_eq!(plain.certificate.complete_when, None);
}

#[test]
fn the_certificate_table_is_validated() {
    let long = "x".repeat(31);
    for (extra, want) in [
        ("phrase = \"\"\n", "`phrase` must be 1 to 30 characters"),
        ("phrase = \"   \"\n", "`phrase` must be 1 to 30 characters"),
        (
            &format!("phrase = \"{long}\"\n")[..],
            "`phrase` must be 1 to 30 characters",
        ),
        (
            "phrase = \"so\\u0007lved\"\n",
            "`phrase` must be 1 to 30 characters",
        ),
        (
            "complete_when = []\n",
            "`complete_when` must list at least one lesson key",
        ),
        (
            "complete_when = [\"nope\"]\n",
            "`complete_when` names \"nope\", but there is no lesson \"nope\" in this module",
        ),
        (
            "complete_when = [\"01-hello\", \"01-hello\"]\n",
            "`complete_when` names \"01-hello\" twice",
        ),
        ("colour = \"gold\"\n", "unknown key `colour`"),
    ] {
        let got = problems(&format!("\n[certificate]\n{extra}"));
        assert!(
            got.iter()
                .any(|p| p.contains("module.toml:") && p.contains(want)),
            "{extra:?}: {got:?}"
        );
    }
    // A 30-character phrase is fine.
    assert!(problems(&format!(
        "\n[certificate]\nphrase = \"{}\"\n",
        "x".repeat(30)
    ))
    .is_empty());
}

#[test]
fn bundled_cases_complete_on_their_final_lesson() {
    for id in ["case-0", "case-1"] {
        let m = load_module(&Path::new("modules").join(id)).unwrap();
        assert_eq!(m.certificate.phrase.as_deref(), Some("solved"), "{id}");
        let last = m.lessons().last().unwrap().key.clone();
        assert_eq!(last, "five-decisions", "{id}");
        assert_eq!(m.certificate.complete_when, Some(vec![last]), "{id}");
    }
    let adventure = load_module(Path::new("modules/governance-adventures")).unwrap();
    assert_eq!(adventure.certificate, Default::default());
    assert_eq!(certificate::phrase(&adventure), "completed");
}

// ---------- the rule and the wording ----------

#[test]
fn by_default_every_lesson_must_be_done() {
    let m = load("");
    assert!(!course_complete(&m, &keys(&[])));
    assert!(!course_complete(&m, &keys(&["01-hello"])));
    assert!(course_complete(&m, &keys(&["01-hello", "02-file"])));
}

#[test]
fn complete_when_needs_only_the_listed_lessons() {
    let m = load("\n[certificate]\ncomplete_when = [\"02-file\"]\n");
    assert!(!course_complete(&m, &keys(&["01-hello"])));
    assert!(course_complete(&m, &keys(&["02-file"])));
    let both = load("\n[certificate]\ncomplete_when = [\"01-hello\", \"02-file\"]\n");
    assert!(!course_complete(&both, &keys(&["02-file"])));
    assert!(course_complete(&both, &keys(&["01-hello", "02-file"])));
}

#[test]
fn the_phrase_defaults_from_the_kind() {
    let tech = load("");
    assert_eq!(tech.kind, "tech");
    assert_eq!(certificate::phrase(&tech), "completed");
    let mut case = tech.clone();
    case.kind = "case".into();
    assert_eq!(certificate::phrase(&case), "solved");
    case.kind = "adventure".into();
    assert_eq!(certificate::phrase(&case), "completed");
    let own = load("\n[certificate]\nphrase = \"mastered\"\n");
    assert_eq!(certificate::phrase(&own), "mastered");
}

#[test]
fn completed_on_is_the_first_completing_pass() {
    let m = load("");
    let events = vec![
        pass("02-file", 300, 1),
        pass("01-hello", 100, 1),
        // A second pass of a done lesson later changes nothing.
        pass("01-hello", 500, 1),
    ];
    assert_eq!(certificate::completed_at(&events, &m), Some(300));
    assert_eq!(certificate::completed_at(&events[1..], &m), None);
    // With `complete_when`, the listed lesson's pass decides.
    let listed = load("\n[certificate]\ncomplete_when = [\"01-hello\"]\n");
    assert_eq!(certificate::completed_at(&events, &listed), Some(100));
}

#[test]
fn a_certificate_stays_once_earned_after_a_revision_change() {
    let dir = mini_with("");
    let root = dir.path().join("mini");
    let mut events = vec![pass("01-hello", 100, 1), pass("02-file", 200, 1)];
    let before = load_module(&root).unwrap();
    assert!(certificate::status(&events, &before).is_complete());
    // The file lesson is revised in 0.2.0: its pass no longer counts as
    // done, and the learner opens it again and fails at the new revision...
    let after = revise(&root, "02-file", "0.2.0");
    events.push(event(EventKind::Attempt, "02-file", 300, 2, "0.2.0"));
    let done = trainer::progress::done_keys(&events, &after);
    assert!(!course_complete(&after, &done));
    // ...but the certificate earned at 200 stays.
    assert_eq!(certificate::completed_at(&events, &after), Some(200));
    match certificate::status(&events, &after) {
        Progress::Complete {
            completed_at,
            lessons,
        } => {
            assert_eq!(completed_at, 200);
            assert_eq!(lessons, 2);
        }
        other => panic!("{other:?}"),
    }
}

/// A pass from before a revision never combines with passes made after
/// it: the course was never complete at the lessons' revisions of the
/// time, so there is no certificate until the revised lesson is passed
/// again (Certificates_Design section 2).
#[test]
fn stale_passes_never_combine_with_later_ones() {
    let dir = mini_with("");
    let root = dir.path().join("mini");
    let m = revise(&root, "01-hello", "0.2.0");
    let mut events = vec![
        pass("01-hello", 100, 1),
        event(EventKind::Passed, "02-file", 200, 1, "0.2.0"),
    ];
    assert_eq!(certificate::completed_at(&events, &m), None);
    assert_eq!(
        certificate::status(&events, &m),
        Progress::Incomplete {
            done: 1,
            total: 2,
            remaining: vec!["Say hello".to_string()],
        }
    );
    // Passing it again at revision 2 completes the course then.
    events.push(event(EventKind::Passed, "01-hello", 300, 2, "0.2.0"));
    assert_eq!(certificate::completed_at(&events, &m), Some(300));
}

/// The learner's own history can show a revision too: an event on a
/// lesson at a newer revision makes an older pass of it stale from then
/// on, even when the module has moved on again since.
#[test]
fn a_newer_revision_in_the_history_makes_an_old_pass_stale() {
    let dir = mini_with("");
    let root = dir.path().join("mini");
    let m = revise(&root, "02-file", "0.3.0");
    let events = vec![
        pass("02-file", 100, 1),
        event(EventKind::Attempt, "02-file", 150, 2, "0.2.0"),
        event(EventKind::Passed, "01-hello", 200, 1, "0.2.0"),
    ];
    assert_eq!(certificate::completed_at(&events, &m), None);
    // Without the attempt there is nothing to tell the stale pass from a
    // current one at 200, so the certificate counts as earned then.
    let older = [events[0].clone(), events[2].clone()];
    assert_eq!(certificate::completed_at(&older, &m), Some(200));
}

/// A lesson revised without a new module version leaves no way to tell
/// passes made before the revision from passes made after it, so they are
/// all taken as made at the current version: safe against a certificate
/// nobody earned, at the cost of one earned before such a revision.
#[test]
fn a_revision_without_a_new_version_counts_against_old_passes() {
    let dir = mini_with("");
    let root = dir.path().join("mini");
    let m = revise(&root, "02-file", "0.1.0");
    let events = vec![pass("01-hello", 100, 1), pass("02-file", 200, 1)];
    assert_eq!(certificate::completed_at(&events, &m), None);
}

/// A history spanning versions, where one lesson was revised and the other
/// was not: re-passing only the revised lesson at the current version
/// earns the certificate, and the unrevised lesson's old pass still counts.
#[test]
fn an_unrevised_lessons_old_pass_still_counts() {
    let dir = mini_with("");
    let root = dir.path().join("mini");
    let m = revise(&root, "02-file", "0.2.0");
    let events = vec![
        pass("01-hello", 100, 1),
        pass("02-file", 200, 1),
        event(EventKind::Attempt, "02-file", 300, 2, "0.2.0"),
        event(EventKind::Passed, "02-file", 400, 2, "0.2.0"),
    ];
    // Earned at 200 under 0.1.0, and kept.
    assert_eq!(certificate::completed_at(&events, &m), Some(200));
    // A learner who only started 01-hello under 0.1.0 and finished at 0.2.0.
    let later = vec![
        pass("01-hello", 100, 1),
        event(EventKind::Passed, "02-file", 400, 2, "0.2.0"),
    ];
    assert_eq!(certificate::completed_at(&later, &m), Some(400));
}

/// Complete now always means a certificate, even when the history knows a
/// revision newer than the one the module has today.
#[test]
fn complete_now_always_has_a_certificate() {
    let m = load("");
    let events = vec![
        event(EventKind::Attempt, "02-file", 100, 3, "0.1.0"),
        pass("01-hello", 200, 1),
        pass("02-file", 300, 1),
    ];
    let done = trainer::progress::done_keys(&events, &m);
    assert!(course_complete(&m, &done));
    assert_eq!(certificate::completed_at(&events, &m), Some(300));
}

/// The number of lessons on a certificate counts the passes up to the
/// moment it was earned, so a reprint later says the same.
#[test]
fn the_lesson_count_stops_at_the_completing_pass() {
    let m = load("\n[certificate]\ncomplete_when = [\"01-hello\"]\n");
    let events = vec![pass("01-hello", 100, 1), pass("02-file", 200, 1)];
    assert_eq!(
        certificate::status(&events, &m),
        Progress::Complete {
            completed_at: 100,
            lessons: 1,
        }
    );
}

#[test]
fn not_complete_says_what_is_left() {
    let m = load("");
    let events = vec![pass("01-hello", 100, 1)];
    assert_eq!(
        certificate::status(&events, &m),
        Progress::Incomplete {
            done: 1,
            total: 2,
            remaining: vec!["Edit a file".to_string()],
        }
    );
    // With `complete_when`, only the listed lessons are left to do.
    let listed = load("\n[certificate]\ncomplete_when = [\"02-file\"]\n");
    assert_eq!(
        certificate::status(&[], &listed),
        Progress::Incomplete {
            done: 0,
            total: 2,
            remaining: vec!["Edit a file".to_string()],
        }
    );
}

#[test]
fn the_date_is_the_learners_own() {
    // 2026-11-02 23:30 UTC is 2026-11-03 in Sydney (+11:00).
    let at = 1_793_662_200;
    assert_eq!(certificate::date(at, 0), "2026-11-02");
    assert_eq!(certificate::date(at, 660), "2026-11-03");
}

// ---------- Detective Terry ----------

/// The detective unlocks on the shared rule: a course with
/// `complete_when` is finished by its listed lessons alone, worked out
/// the same three ways.
#[test]
fn the_detective_rule_uses_the_shared_function() {
    let m = load("\n[certificate]\ncomplete_when = [\"01-hello\"]\n");
    let events = vec![pass("01-hello", 100, 1)];
    let modules = [m.clone()];
    assert!(Standing::of(&events, &modules).finished_course);
    let summary = trainer::game::summarise(&events, &modules, 0, 0);
    assert!(summary.modules[0].complete);
    let parts = Standing::from_parts(summary.xp, summary.modules.iter().map(|m| m.complete));
    assert_eq!(parts, Standing::of(&events, &modules));
    let before = Standing::of(&[], &modules);
    assert!(!before.finished_course);
    assert!(
        before
            .after_pass(20, &m, &keys(&["01-hello"]))
            .finished_course
    );
    assert!(
        !before
            .after_pass(20, &load(""), &keys(&["01-hello"]))
            .finished_course
    );
}

// ---------- the API ----------

struct Local {
    app: Router,
    state: AppState,
    who: String,
    _data: tempfile::TempDir,
    _modules: tempfile::TempDir,
}

impl Local {
    fn new(extra: &str) -> Self {
        let modules_dir = mini_with(extra);
        let data = tempfile::tempdir().unwrap();
        let (modules, errors) = load_modules(modules_dir.path());
        assert!(errors.is_empty(), "{errors:?}");
        let modules = Arc::new(SharedModules::new(modules, errors));
        let state = AppState::local(modules, data.path(), 4747, None).unwrap();
        let who = state.store.create_learner("Alex Davis").unwrap().id;
        Local {
            app: app(state.clone()),
            state,
            who,
            _data: data,
            _modules: modules_dir,
        }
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

    async fn get(&self, path: &str) -> Value {
        let (status, v) = self.call("GET", path, None).await;
        assert_eq!(status, StatusCode::OK, "{path}: {v}");
        v
    }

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
}

#[tokio::test]
async fn the_certificate_api_in_both_states() {
    let local = Local::new("");
    let v = local.get("/api/certificate/mini").await;
    assert_eq!(
        v,
        json!({
            "complete": false,
            "title": "Mini",
            "done": 0,
            "total": 2,
            "remaining": ["Say hello", "Edit a file"],
        })
    );
    local.pass_hello().await;
    local.pass_file().await;
    let v = local.get("/api/certificate/mini?tz=660").await;
    let events = local.state.store.events_for(&local.who).unwrap();
    let last = events.iter().map(|e| e.at).max().unwrap();
    assert_eq!(
        v,
        json!({
            "complete": true,
            "name": "Alex Davis",
            "phrase": "completed",
            "title": "Mini",
            "completed_on": certificate::date(last, 660),
            "completed_at": last,
            "lessons": 2,
            "issuer": "Training",
            "avatar": "terry",
        })
    );
    // An unknown course, and a bad time zone.
    let (status, _) = local.call("GET", "/api/certificate/nope", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = local
        .call("GET", "/api/certificate/mini?tz=9999", None)
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_certificate_carries_the_chosen_avatar_and_the_theme_name() {
    let local =
        Local::new("\n[certificate]\nphrase = \"solved\"\ncomplete_when = [\"01-hello\"]\n");
    local.pass_hello().await;
    // Solving it unlocks the detective, which is then chosen.
    let (status, v) = local
        .call("PUT", "/api/prefs", Some(json!({"avatar": "detective"})))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // A custom theme names the deployment.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let arcade = std::fs::read_to_string(root.join("themes/arcade/theme.toml")).unwrap();
    let store = ThemeStore::new(&local.state.data_dir);
    assert!(arcade.starts_with("name = \"Arcade\"\n"));
    let ours = arcade.replacen("name = \"Arcade\"", "name = \"Acme Academy\"", 1);
    store.save("acme", &ours).unwrap();
    store.set_active("acme").unwrap();
    let v = local.get("/api/certificate/mini").await;
    assert_eq!(v["complete"], true, "{v}");
    assert_eq!(v["phrase"], "solved");
    assert_eq!(v["lessons"], 1);
    assert_eq!(v["avatar"], "detective");
    assert_eq!(v["issuer"], "Acme Academy");
    // The header's name comes from the same place.
    let theme = local.get("/api/theme").await;
    assert_eq!(theme["app_name"], "Acme Academy");
}

#[tokio::test]
async fn solving_by_one_route_unlocks_the_detective() {
    let local = Local::new("\n[certificate]\ncomplete_when = [\"01-hello\"]\n");
    let v = local.pass_hello().await;
    let new: Vec<&str> = v["new_avatars"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x["id"].as_str()).collect())
        .unwrap_or_default();
    assert!(new.contains(&"detective"), "{v}");
}

#[tokio::test]
async fn progress_and_the_course_page_say_when_a_course_is_complete() {
    let local = Local::new("");
    let p = local.get("/api/progress").await;
    assert_eq!(p["modules"][0]["complete"], false, "{p}");
    assert_eq!(p["modules"][0]["certificate"], false, "{p}");
    let m = local.get("/api/modules/mini").await;
    assert_eq!(m["certificate"], Value::Null, "{m}");
    local.pass_hello().await;
    local.pass_file().await;
    let p = local.get("/api/progress").await;
    assert_eq!(p["modules"][0]["complete"], true, "{p}");
    assert_eq!(p["modules"][0]["certificate"], true, "{p}");
    let m = local.get("/api/modules/mini").await;
    assert_eq!(m["certificate"], json!({"phrase": "completed"}), "{m}");
    // With the game layer off, certificates still show.
    let (status, v) = local
        .call("PUT", "/api/prefs", Some(json!({"game": false})))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let p = local.get("/api/progress").await;
    assert_eq!(p["modules"][0]["certificate"], true, "{p}");
    assert_eq!(local.get("/api/certificate/mini").await["complete"], true);
}
