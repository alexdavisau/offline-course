//! Plan 2e Task 8: course assignment. A manager assigns a course (or some
//! of its chapters) to people, with an optional due date; each person sees
//! it under "Assigned to you" (`GET /api/assigned`), and managers see
//! progress per assignee, counted from each person's own identity set
//! (an event table's `team:` id never counts). No live assignment may
//! reach someone who can't see its course (E10).
//!
//! The server's bundled folder is `tests/fixtures_events` (the bundled id
//! `events`); the import is `larch`, the neutral `notes` course with a
//! second chapter.

#[path = "support/zips.rs"]
mod zips;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::policy::FacilitatorScope;
use trainer::courses::vet::{Job, JobState};
use trainer::courses::CourseStore;
use trainer::progress::{Event, EventKind};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};
use zips::*;

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const ID: &str = "larch";
const TITLE: &str = "Larch Grove Primer";
/// The bundled course in `tests/fixtures_events`.
const BUNDLED: &str = "events";

fn larch(version: &str) -> Files {
    let lesson = |key: &str, expected: &str| {
        format!(
            "+++\nkey = \"{key}\"\nwork_area = \"answer\"\nproject = true\n\n[check]\n\
             type = \"answer\"\nexpected = \"{expected}\"\n+++\n# {key}\n\n## Concept\n\n\
             A colour.\n\n## Example\n\nGrass is green.\n\n## Try it\n\nType it.\n\n\
             ## Check\n\nYour answer must equal `{expected}`.\n"
        )
    };
    let files = versioned(course("notes"), version);
    let files = with(
        files,
        "module.toml",
        &format!(
            "id = \"{ID}\"\nversion = \"{version}\"\ntitle = \"{TITLE}\"\nkind = \"tech\"\nsummary = \"s\"\n"
        ),
    );
    let files = with(
        files,
        "01-start/01-colour/lesson.md",
        &lesson("colour", "blue"),
    );
    let files = with(files, "02-more/_chapter.md", "# More\n");
    let files = with(
        files,
        "02-more/01-shade/lesson.md",
        &lesson("shade", "green"),
    );
    with(files, "solutions/02-more/01-shade/answer.txt", "green\n")
}

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    app: Router,
    ada: User,
    fay: User,
    lee: User,
    kim: User,
}

impl Env {
    fn new() -> Self {
        Self::with_scope(FacilitatorScope::default())
    }

    fn with_scope(scope: FacilitatorScope) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(bundled.clone()),
            data_dir: data.clone(),
            courses: store,
        });
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.clone(),
            modules_dir: Some(bundled),
            facilitator_course_scope: scope,
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::<String>::new()));
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(move |line| log.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let server = state.server.clone().unwrap();
        let user = |name: &str, roles: &[UserRole]| {
            server
                .accounts
                .create_user(name, name, None, roles)
                .unwrap()
        };
        Env {
            ada: user("ada", &[UserRole::Admin]),
            fay: user("fay", &[UserRole::Learner, UserRole::Facilitator]),
            lee: user("lee", &[UserRole::Learner]),
            kim: user("kim", &[UserRole::Learner]),
            _tmp: tmp,
            data,
            state,
            app,
        }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, name: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(name, &format!("{name} display"), None, roles)
            .unwrap()
    }

    fn cookie(&self, user: &User) -> String {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<(&str, Vec<u8>)>,
    ) -> (StatusCode, Vec<u8>) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
        }
        let body = match body {
            Some((ty, bytes)) => {
                req = req.header("content-type", ty);
                Body::from(bytes)
            }
            None => Body::empty(),
        };
        let res = self
            .app
            .clone()
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, bytes)
    }

    async fn json(
        &self,
        method: Method,
        path: &str,
        user: &User,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let body = body.map(|b| ("application/json", b.to_string().into_bytes()));
        let (status, bytes) = self.call(method, path, Some(user), body).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, path: &str, user: &User) -> (StatusCode, Value) {
        self.json(Method::GET, path, user, None).await
    }

    /// Imports `larch` as Fay and waits for it to be installed.
    async fn import(&self) {
        let body = Some((
            "application/zip",
            zip_course(&format!("{ID}/"), &larch("1.0.0")),
        ));
        let (status, bytes) = self
            .call(
                Method::POST,
                "/api/manage/courses/upload",
                Some(&self.fay),
                body,
            )
            .await;
        let v: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(status, StatusCode::ACCEPTED, "{v}");
        let job: Job = self
            .server()
            .jobs
            .wait(v["job"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(job.state, JobState::Done, "{job:#?}");
    }

    async fn assign(&self, by: &User, body: Value) -> (StatusCode, Value) {
        self.json(Method::POST, "/api/manage/assignments", by, Some(body))
            .await
    }

    /// Assigns `larch` to `people` as Fay; the new assignments' ids.
    async fn assign_ok(&self, people: &[&User], extra: Value) -> Vec<String> {
        let mut body = json!({
            "course": ID,
            "targets": people.iter().map(|u| json!({"user": u.id})).collect::<Vec<_>>(),
        });
        for (k, v) in extra.as_object().unwrap() {
            body[k] = v.clone();
        }
        let (status, v) = self.assign(&self.fay, body).await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        v["assignments"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["id"].as_str().unwrap().to_string())
            .collect()
    }

    async fn assigned(&self, user: &User) -> Value {
        let (status, v) = self.get("/api/assigned", user).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    async fn progress(&self, assignment: &str) -> Vec<Value> {
        let path = format!("/api/manage/assignments/{assignment}/progress");
        let (status, v) = self.get(&path, &self.fay).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v["people"].as_array().unwrap().clone()
    }

    async fn pass(&self, user: &User, key: &str, answer: &str) {
        let path = format!("/api/lessons/{ID}/{key}/check");
        let (status, v) = self
            .json(Method::POST, &path, user, Some(json!({"answer": answer})))
            .await;
        assert_eq!(status, StatusCode::OK, "{v}");
        assert_eq!(v["passed"], true, "{v}");
    }

    async fn hide_from_all_but(&self, users: &[&User]) -> (StatusCode, Value) {
        let targets: Vec<Value> = users.iter().map(|u| json!({"user": u.id})).collect();
        self.json(
            Method::PUT,
            &format!("/api/manage/courses/{ID}/visibility"),
            &self.fay,
            Some(json!({"mode": "only", "targets": targets})),
        )
        .await
    }

    /// The `cm_log` rows with `action`, as (outcome, course, data).
    fn log_rows(&self, action: &str) -> Vec<(String, Option<String>, Value)> {
        let conn = rusqlite::Connection::open(self.data.join("progress.db")).unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT outcome, course_id, data_json FROM cm_log WHERE action = ?1 ORDER BY seq",
            )
            .unwrap();
        stmt.query_map([action], |r| {
            let data: String = r.get(2)?;
            Ok((r.get(0)?, r.get(1)?, serde_json::from_str(&data).unwrap()))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
    }
}

fn person<'a>(people: &'a [Value], user: &User) -> &'a Value {
    people
        .iter()
        .find(|p| p["user"]["id"] == user.id.as_str())
        .unwrap_or_else(|| panic!("{} missing from {people:?}", user.username))
}

#[tokio::test(flavor = "multi_thread")]
async fn assign_to_person_shows_in_assigned_to_you() {
    let env = Env::new();
    env.import().await;
    assert_eq!(env.assigned(&env.lee).await["assigned"], json!([]));
    env.assign_ok(&[&env.lee], json!({"due_on": "2026-11-01"}))
        .await;
    // A bundled course can be assigned too; with no due date it sorts last.
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": BUNDLED, "targets": [{"user": env.lee.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");

    let mine = env.assigned(&env.lee).await;
    let items = mine["assigned"].as_array().unwrap();
    assert_eq!(items.len(), 2, "{mine}");
    let first = &items[0];
    assert_eq!(first["course"], ID);
    assert_eq!(first["title"], TITLE);
    assert_eq!(first["chapters"], Value::Null);
    assert_eq!(first["due_on"], "2026-11-01");
    assert_eq!(first["assigned_by"], "fay");
    assert_eq!(
        (first["done"].as_u64(), first["total"].as_u64()),
        (Some(0), Some(2))
    );
    assert_eq!(items[1]["course"], BUNDLED);
    assert_eq!(items[1]["due_on"], Value::Null);
    // The reminder seam: dated, unfinished work only.
    let due = mine["due"].as_array().unwrap();
    assert_eq!(due.len(), 1, "{mine}");
    assert_eq!(due[0]["course"], ID);

    // Someone else sees nothing; signed out is 401.
    assert_eq!(env.assigned(&env.kim).await["assigned"], json!([]));
    let (status, _) = env.call(Method::GET, "/api/assigned", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // The manager's list names the assignee.
    let (status, list) = env
        .get(&format!("/api/manage/assignments?course={ID}"), &env.fay)
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let rows = list["assignments"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{list}");
    assert_eq!(rows[0]["target"]["user"]["username"], "lee");
    // The course page counts them.
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(detail["assignments"]["people"], 1, "{detail}");

    // The same person twice is refused; an unknown person or course too.
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": env.lee.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": "nobody"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": "nope", "targets": [{"user": env.kim.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = env
        .assign(&env.fay, json!({"course": ID, "targets": []}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test(flavor = "multi_thread")]
async fn due_date_optional_and_validated() {
    let env = Env::new();
    env.import().await;
    let a = env.assign_ok(&[&env.lee], json!({})).await;
    assert_eq!(
        env.assigned(&env.lee).await["assigned"][0]["due_on"],
        Value::Null
    );
    for bad in [
        "2026-02-30",
        "2026-2-03",
        "2026-13-01",
        "2027-02-29",
        "tomorrow",
        "",
    ] {
        let (status, v) = env
            .assign(
                &env.fay,
                json!({"course": ID, "targets": [{"user": env.kim.id}], "due_on": bad}),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {v}");
    }
    env.assign_ok(&[&env.kim], json!({"due_on": "2028-02-29"}))
        .await;
    let path = format!("/api/manage/assignments/{}", a[0]);
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"due_on": "2026-02-30"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, v) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"due_on": "2026-12-24"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        env.assigned(&env.lee).await["assigned"][0]["due_on"],
        "2026-12-24"
    );
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"due_on": null})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        env.assigned(&env.lee).await["assigned"][0]["due_on"],
        Value::Null
    );
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"colour": "red"})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test(flavor = "multi_thread")]
async fn chapter_scope_counts_only_those_chapters() {
    let env = Env::new();
    env.import().await;
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": env.lee.id}], "chapters": ["09-none"]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let a = env
        .assign_ok(&[&env.lee], json!({"chapters": ["02-more"]}))
        .await;
    let item = &env.assigned(&env.lee).await["assigned"][0];
    assert_eq!(item["chapters"], json!(["02-more"]));
    assert_eq!(
        (item["done"].as_u64(), item["total"].as_u64()),
        (Some(0), Some(1))
    );

    // A lesson outside the scope doesn't count.
    env.pass(&env.lee, "colour", "blue").await;
    let p = env.progress(&a[0]).await;
    assert_eq!(person(&p, &env.lee)["done"], 0);
    assert_eq!(person(&p, &env.lee)["total"], 1);
    assert_eq!(person(&p, &env.lee)["status"], "not_started");
    env.pass(&env.lee, "shade", "green").await;
    let p = env.progress(&a[0]).await;
    assert_eq!(person(&p, &env.lee)["done"], 1);
    assert_eq!(person(&p, &env.lee)["status"], "done");
    let done = &env.assigned(&env.lee).await;
    assert_eq!(done["assigned"][0]["done"], 1);
    // Finished work is no longer due.
    assert_eq!(done["due"], json!([]));

    // Widening the scope to the whole course counts both again.
    let path = format!("/api/manage/assignments/{}", a[0]);
    let (status, v) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"chapters": null})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let p = env.progress(&a[0]).await;
    assert_eq!(
        (p[0]["done"].as_u64(), p[0]["total"].as_u64()),
        (Some(2), Some(2))
    );
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"chapters": []})),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_per_assignee_from_own_identity() {
    let env = Env::new();
    env.import().await;
    let a = env.assign_ok(&[&env.lee, &env.kim], json!({})).await;
    assert_eq!(a.len(), 2);
    // A pass recorded for an event table Lee sat at, linked to him as far
    // as any row can: it is the table's, never his.
    let team = format!("team:{}", uuid::Uuid::new_v4());
    let ev = |kind: EventKind, learner: &str, lesson: &str, detail: Value| Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        learner_id: learner.to_string(),
        device_id: "server".into(),
        module_id: ID.into(),
        module_version: "1.0.0".into(),
        lesson_id: lesson.into(),
        kind,
        detail,
        at: 1_700_000_000,
    };
    env.state
        .store
        .append(&ev(
            EventKind::Passed,
            &team,
            &format!("{ID}/colour"),
            json!({"revision": 99}),
        ))
        .unwrap();
    env.state
        .store
        .append(&ev(
            EventKind::LearnerLinked,
            &env.lee.id,
            "",
            json!({"local_id": team, "server_id": env.lee.id}),
        ))
        .unwrap();
    for id in &a {
        let p = env.progress(id).await;
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(p[0]["done"], 0, "{p:?}");
        assert_eq!(p[0]["status"], "not_started");
        assert_eq!(p[0]["last_activity_at"], Value::Null);
    }
    // His own pass counts, once.
    env.pass(&env.lee, "colour", "blue").await;
    let lee = a
        .iter()
        .find(|id| {
            let conn = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
            let target: String = conn
                .query_row(
                    "SELECT target_id FROM cm_assignments WHERE id = ?1",
                    [id.as_str()],
                    |r| r.get(0),
                )
                .unwrap();
            target == env.lee.id
        })
        .unwrap();
    let p = env.progress(lee).await;
    let row = person(&p, &env.lee);
    assert_eq!(
        (row["done"].as_u64(), row["total"].as_u64()),
        (Some(1), Some(2))
    );
    assert_eq!(row["status"], "in_progress");
    assert!(row["last_activity_at"].as_i64().unwrap() > 1_700_000_000);
    assert_eq!(row["user"]["username"], "lee");
    let mine = env.assigned(&env.kim).await;
    assert_eq!(mine["assigned"][0]["done"], 0, "{mine}");
}

#[tokio::test(flavor = "multi_thread")]
async fn assigning_hidden_course_refused_naming_people() {
    let env = Env::new();
    env.import().await;
    let (status, v) = env.hide_from_all_but(&[&env.kim]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let ned = env.user("ned", &[UserRole::Learner]);
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": env.lee.id}, {"user": env.kim.id}, {"user": ned.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let msg = v["error"].as_str().unwrap();
    assert!(
        msg.contains("lee") && msg.contains("ned") && msg.contains(ID),
        "{msg}"
    );
    assert!(!msg.contains("kim"), "{msg}");
    // Nothing was assigned, Kim included.
    assert_eq!(env.assigned(&env.kim).await["assigned"], json!([]));

    // Reach is judged as a learner would see it (review I1): a facilitator
    // the rule hides it from is refused too, though managers see every
    // course, so a later change of roles can't break the rule.
    let (status, v) = env
        .assign(
            &env.ada,
            json!({"course": ID, "targets": [{"user": env.fay.id}, {"user": env.kim.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("fay"), "{v}");
    let (status, v) = env
        .assign(
            &env.ada,
            json!({"course": ID, "targets": [{"user": env.kim.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");

    // Task 7's half: a rule that would hide the course from an assignee is
    // refused, naming them, and the rule stays as it was.
    let (status, v) = env.hide_from_all_but(&[]).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let msg = v["error"].as_str().unwrap();
    assert!(msg.contains("kim") && msg.contains(ID), "{msg}");
    assert!(!msg.contains("fay"), "{msg}");
    let (status, v) = env
        .json(
            Method::PUT,
            &format!("/api/manage/courses/{ID}/visibility"),
            &env.fay,
            Some(json!({"mode": "except", "targets": [{"user": env.kim.id}]})),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(
        detail["visibility"],
        json!({"mode": "only", "targets": [{"user": env.kim.id}]})
    );
    // Once the assignment goes, the rule can change.
    let (_, list) = env
        .get(&format!("/api/manage/assignments?course={ID}"), &env.fay)
        .await;
    for a in list["assignments"].as_array().unwrap() {
        let path = format!("/api/manage/assignments/{}", a["id"].as_str().unwrap());
        let (status, _) = env.json(Method::DELETE, &path, &env.fay, None).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, v) = env.hide_from_all_but(&[]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn removed_course_drops_from_assigned_to_you() {
    let env = Env::new();
    env.import().await;
    let a = env
        .assign_ok(&[&env.lee, &env.kim], json!({"due_on": "2026-11-01"}))
        .await;
    // A removed assignment drops at once.
    let path = format!("/api/manage/assignments/{}", a[1]);
    let (status, _) = env.json(Method::DELETE, &path, &env.fay, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.assigned(&env.kim).await["assigned"], json!([]));
    let (status, _) = env.json(Method::DELETE, &path, &env.fay, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = env.get(&format!("{path}/progress"), &env.fay).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        env.assigned(&env.lee).await["assigned"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let (status, v) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/courses/{ID}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let mine = env.assigned(&env.lee).await;
    assert_eq!(mine["assigned"], json!([]), "{mine}");
    assert_eq!(mine["due"], json!([]), "{mine}");
    assert!(!String::from_utf8_lossy(&serde_json::to_vec(&mine).unwrap()).contains(TITLE));
    // A removed course can't be assigned.
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": env.kim.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn assignment_changes_logged() {
    let env = Env::new();
    env.import().await;
    let a = env
        .assign_ok(&[&env.lee], json!({"due_on": "2026-11-01"}))
        .await;
    let path = format!("/api/manage/assignments/{}", a[0]);
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"due_on": "2026-11-02"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // A refusal is a row too.
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": env.lee.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = env.json(Method::DELETE, &path, &env.fay, None).await;
    assert_eq!(status, StatusCode::OK);

    let assign = env.log_rows("assign");
    let outcomes: Vec<&str> = assign.iter().map(|(o, _, _)| o.as_str()).collect();
    assert_eq!(outcomes, ["ok", "refused"], "{assign:#?}");
    assert_eq!(assign[0].1.as_deref(), Some(ID));
    assert_eq!(assign[0].2["assignments"][0]["id"], a[0].as_str());
    assert_eq!(
        assign[0].2["assignments"][0]["target"],
        json!({"user": env.lee.id})
    );
    assert_eq!(assign[0].2["due_on"], "2026-11-01");
    let change = env.log_rows("assign_change");
    assert_eq!(change.len(), 1, "{change:#?}");
    assert_eq!(change[0].0, "ok");
    assert_eq!(change[0].2["from"]["due_on"], "2026-11-01");
    assert_eq!(change[0].2["to"]["due_on"], "2026-11-02");
    let gone = env.log_rows("unassign");
    assert_eq!(gone.len(), 1, "{gone:#?}");
    assert_eq!((gone[0].0.as_str(), gone[0].1.as_deref()), ("ok", Some(ID)));
    // The course page shows them.
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    let actions: Vec<&str> = detail["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["action"].as_str().unwrap())
        .collect();
    assert!(
        actions.contains(&"assign") && actions.contains(&"unassign"),
        "{actions:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn people_picker_returns_no_secrets() {
    let env = Env::new();
    let gone = env.user("gone", &[UserRole::Learner]);
    env.server().accounts.set_disabled(&gone.id, true).unwrap();
    env.user("staff", &[UserRole::Facilitator]);
    // Admins without the facilitator role reach it (E38), as do facilitators.
    for who in [&env.ada, &env.fay] {
        let (status, v) = env.get("/api/manage/people", who).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        let rows = v.as_array().unwrap();
        let names: Vec<&str> = rows
            .iter()
            .map(|r| r["username"].as_str().unwrap())
            .collect();
        // Enabled accounts with a role (roles are additive).
        assert_eq!(names, ["ada", "fay", "kim", "lee", "staff"], "{v}");
        for r in rows {
            let mut keys: Vec<&String> = r.as_object().unwrap().keys().collect();
            keys.sort();
            assert_eq!(keys, ["display_name", "id", "username"], "{r}");
        }
    }
    let (_, v) = env.get("/api/manage/people?q=LE", &env.ada).await;
    assert_eq!(v.as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v[0]["id"], env.lee.id.as_str());
    let (status, _) = env.get("/api/manage/people", &env.lee).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread")]
async fn own_scope_applies_to_assignments() {
    for scope in [FacilitatorScope::All, FacilitatorScope::Own] {
        let env = Env::with_scope(scope);
        env.import().await;
        let gus = env.user("gus", &[UserRole::Facilitator]);
        let a = env.assign_ok(&[&env.lee], json!({})).await;
        let path = format!("/api/manage/assignments/{}", a[0]);
        let own = scope == FacilitatorScope::Own;
        let want = if own {
            StatusCode::FORBIDDEN
        } else {
            StatusCode::CREATED
        };
        let (status, v) = env
            .assign(
                &gus,
                json!({"course": ID, "targets": [{"user": env.kim.id}]}),
            )
            .await;
        assert_eq!(status, want, "{scope:?}: {v}");
        let want = if own {
            StatusCode::FORBIDDEN
        } else {
            StatusCode::OK
        };
        let (status, _) = env
            .json(
                Method::PATCH,
                &path,
                &gus,
                Some(json!({"due_on": "2026-11-01"})),
            )
            .await;
        assert_eq!(status, want, "{scope:?}");
        // Reads need only the role.
        let (status, _) = env.get(&format!("{path}/progress"), &gus).await;
        assert_eq!(status, StatusCode::OK, "{scope:?}");
        let (status, _) = env.json(Method::DELETE, &path, &gus, None).await;
        assert_eq!(status, want, "{scope:?}");
        // An admin always may; a bundled course has no owner, so under
        // `own` only admins assign it.
        let (status, _) = env
            .assign(
                &env.ada,
                json!({"course": BUNDLED, "targets": [{"user": env.kim.id}]}),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{scope:?}");
        let want = if own {
            StatusCode::FORBIDDEN
        } else {
            StatusCode::CREATED
        };
        let (status, _) = env
            .assign(
                &gus,
                json!({"course": BUNDLED, "targets": [{"user": env.lee.id}]}),
            )
            .await;
        assert_eq!(status, want, "{scope:?}");
        if own {
            let rows = env.log_rows("assign");
            assert!(rows.iter().any(|(o, _, _)| o == "forbidden"), "{rows:#?}");
        }
        // The course page says so, so the assign form shows only where
        // it would work (M10).
        for (course, who, may) in [
            (BUNDLED, &env.ada, true),
            (BUNDLED, &gus, !own),
            (ID, &gus, !own),
            (ID, &env.ada, true),
        ] {
            let (status, v) = env.get(&format!("/api/manage/courses/{course}"), who).await;
            assert_eq!(status, StatusCode::OK, "{v}");
            assert_eq!(
                v["can_assign"], may,
                "{scope:?} {course} {}: {v}",
                who.username
            );
        }
    }
}

// ------------------------------------------------- standing groups (Alex Q3)

impl Env {
    /// Creates a group called `name` holding `people`, as Fay; its id.
    async fn group(&self, name: &str, people: &[&User]) -> String {
        let (status, v) = self
            .json(
                Method::POST,
                "/api/manage/groups",
                &self.fay,
                Some(json!({"name": name})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        let id = v["id"].as_str().unwrap().to_string();
        if !people.is_empty() {
            let add: Vec<&str> = people.iter().map(|u| u.id.as_str()).collect();
            let (status, v) = self.patch_group(&id, json!({"add": add})).await;
            assert_eq!(status, StatusCode::OK, "{v}");
        }
        id
    }

    async fn patch_group(&self, id: &str, body: Value) -> (StatusCode, Value) {
        self.json(
            Method::PATCH,
            &format!("/api/manage/groups/{id}"),
            &self.fay,
            Some(body),
        )
        .await
    }

    async fn set_rule(&self, rule: Value) -> (StatusCode, Value) {
        self.json(
            Method::PUT,
            &format!("/api/manage/courses/{ID}/visibility"),
            &self.fay,
            Some(rule),
        )
        .await
    }

    /// Whether `user`'s library lists the course.
    async fn listed(&self, user: &User) -> bool {
        let (status, list) = self.get("/api/modules", user).await;
        assert_eq!(status, StatusCode::OK, "{list}");
        list.as_array().unwrap().iter().any(|m| m["id"] == ID)
    }

    async fn groups(&self) -> Vec<Value> {
        let (status, v) = self.get("/api/manage/groups", &self.fay).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v["groups"].as_array().unwrap().clone()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn group_assignment_reaches_every_member() {
    let env = Env::new();
    env.import().await;
    let ned = env.user("ned", &[UserRole::Learner]);
    let g = env.group("Blue team", &[&env.lee, &env.kim]).await;
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": g}], "due_on": "2026-11-05"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    let a = v["assignments"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(v["assignments"][0]["target"]["group"]["name"], "Blue team");
    for u in [&env.lee, &env.kim] {
        let mine = env.assigned(u).await;
        assert_eq!(mine["assigned"][0]["course"], ID, "{}: {mine}", u.username);
    }
    assert_eq!(env.assigned(&ned).await["assigned"], json!([]));
    let p = env.progress(&a).await;
    assert_eq!(p.len(), 2, "{p:?}");
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(detail["assignments"], json!({"people": 2, "groups": 1}));

    // Members joining and leaving change who it reaches.
    let (status, v) = env
        .patch_group(&g, json!({"add": [ned.id], "remove": [env.kim.id]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(env.assigned(&ned).await["assigned"][0]["course"], ID);
    assert_eq!(env.assigned(&env.kim).await["assigned"], json!([]));
    let p = env.progress(&a).await;
    let names: Vec<&str> = p
        .iter()
        .map(|r| r["user"]["username"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["lee", "ned"]);

    // The same group twice is refused; so is an unknown one.
    let (status, v) = env
        .assign(&env.fay, json!({"course": ID, "targets": [{"group": g}]}))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("Blue team"), "{v}");
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": "nope"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    // Someone reached both directly and through the group sees each.
    env.assign_ok(&[&env.lee], json!({"chapters": ["01-start"]}))
        .await;
    assert_eq!(
        env.assigned(&env.lee).await["assigned"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn group_visibility_rules() {
    let env = Env::new();
    env.import().await;
    let ned = env.user("ned", &[UserRole::Learner]);
    let g = env.group("Readers", &[&env.lee]).await;
    let (status, v) = env
        .set_rule(json!({"mode": "only", "targets": [{"group": g}, {"user": ned.id}]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(env.listed(&env.lee).await && env.listed(&ned).await);
    assert!(!env.listed(&env.kim).await);
    let (status, _) = env.patch_group(&g, json!({"add": [env.kim.id]})).await;
    assert_eq!(status, StatusCode::OK);
    assert!(env.listed(&env.kim).await);

    let (status, v) = env
        .set_rule(json!({"mode": "except", "targets": [{"group": g}]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(!env.listed(&env.lee).await && !env.listed(&env.kim).await);
    assert!(env.listed(&ned).await);
    // A manager in the group still sees it.
    let (status, _) = env.patch_group(&g, json!({"add": [env.fay.id]})).await;
    assert_eq!(status, StatusCode::OK);
    assert!(env.listed(&env.fay).await);

    // An unknown group can't be named.
    let (status, v) = env
        .set_rule(json!({"mode": "only", "targets": [{"group": "nope"}]}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(
        detail["visibility"],
        json!({"mode": "except", "targets": [{"group": g}]})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn group_member_change_cannot_orphan_an_assignment() {
    let env = Env::new();
    env.import().await;
    let ned = env.user("ned", &[UserRole::Learner]);
    let readers = env.group("Readers", &[&env.lee, &env.kim]).await;
    let (status, _) = env
        .set_rule(json!({"mode": "only", "targets": [{"group": readers}]}))
        .await;
    assert_eq!(status, StatusCode::OK);
    env.assign_ok(&[&env.kim], json!({})).await;

    // Taking Kim out of the only group that lets her see it is refused,
    // naming her and the course, and she stays in.
    let (status, v) = env
        .patch_group(&readers, json!({"remove": [env.kim.id]}))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let msg = v["error"].as_str().unwrap();
    assert!(msg.contains("kim") && msg.contains(ID), "{msg}");
    let members = |groups: &[Value]| -> Vec<String> {
        let g = groups.iter().find(|g| g["id"] == readers.as_str()).unwrap();
        g["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["username"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(members(&env.groups().await), ["kim", "lee"]);
    // Lee has no assignment, so he can go.
    let (status, v) = env
        .patch_group(&readers, json!({"remove": [env.lee.id]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");

    // Adding someone to an assigned group they can't see through is
    // refused too.
    let crew = env.group("Crew", &[&env.kim]).await;
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": crew}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    let (status, v) = env.patch_group(&crew, json!({"add": [ned.id]})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    let msg = v["error"].as_str().unwrap();
    assert!(msg.contains("ned") && msg.contains(ID), "{msg}");
    assert!(!msg.contains("kim"), "{msg}");
    assert_eq!(env.assigned(&ned).await["assigned"], json!([]));

    // And joining a group a rule excludes.
    let (status, _) = env
        .set_rule(json!({"mode": "except", "targets": [{"group": readers}]}))
        .await;
    assert_eq!(
        status,
        StatusCode::CONFLICT,
        "Kim is a Reader with assignments"
    );
    let (status, v) = env.set_rule(json!({"mode": "all"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let blocked = env.group("Blocked", &[]).await;
    let (status, _) = env
        .set_rule(json!({"mode": "except", "targets": [{"group": blocked}]}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = env
        .patch_group(&blocked, json!({"add": [env.kim.id]}))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("kim"), "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_a_group_named_by_a_rule_is_refused() {
    let env = Env::new();
    env.import().await;
    let readers = env.group("Readers", &[&env.lee]).await;
    let crew = env.group("Crew", &[&env.kim]).await;
    let (status, _) = env
        .set_rule(json!({"mode": "except", "targets": [{"group": readers}]}))
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": crew}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    let a = v["assignments"][0]["id"].as_str().unwrap().to_string();

    for (g, why) in [(&readers, "visibility"), (&crew, "assignment")] {
        let (status, v) = env
            .json(
                Method::DELETE,
                &format!("/api/manage/groups/{g}"),
                &env.fay,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::CONFLICT, "{why}: {v}");
        assert!(v["error"].as_str().unwrap().contains(ID), "{why}: {v}");
    }
    assert_eq!(env.groups().await.len(), 2);

    // Once nothing names them they go, and stop counting.
    let (status, _) = env.set_rule(json!({"mode": "all"})).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/assignments/{a}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    for g in [&readers, &crew] {
        let path = format!("/api/manage/groups/{g}");
        let (status, v) = env.json(Method::DELETE, &path, &env.fay, None).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        let (status, _) = env.json(Method::DELETE, &path, &env.fay, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _) = env.patch_group(g, json!({"name": "Again"})).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    assert_eq!(env.groups().await, Vec::<Value>::new());
    // A removed group can't be named again.
    let (status, _) = env
        .set_rule(json!({"mode": "only", "targets": [{"group": readers}]}))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": crew}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test(flavor = "multi_thread")]
async fn group_changes_logged() {
    let env = Env::new();
    let g = env.group("Readers", &[]).await;
    // Names are unique, whatever the case; a blank one is refused.
    for (name, want) in [
        ("readers", StatusCode::CONFLICT),
        ("  ", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let (status, v) = env
            .json(
                Method::POST,
                "/api/manage/groups",
                &env.fay,
                Some(json!({"name": name})),
            )
            .await;
        assert_eq!(status, want, "{name:?}: {v}");
    }
    let (status, v) = env
        .patch_group(&g, json!({"name": "Readers 2", "add": [env.lee.id]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["name"], "Readers 2");
    assert_eq!(v["members"][0]["username"], "lee");
    let (status, _) = env.patch_group(&g, json!({"add": ["nobody"]})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{g}"),
            &env.ada,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // Learners can't touch groups.
    let (status, _) = env.get("/api/manage/groups", &env.lee).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let outcomes = |action: &str| -> Vec<String> {
        env.log_rows(action)
            .into_iter()
            .map(|(o, _, _)| o)
            .collect()
    };
    assert_eq!(outcomes("group_create"), ["ok", "refused", "refused"]);
    assert_eq!(outcomes("group_change"), ["ok", "refused"]);
    assert_eq!(outcomes("group_remove"), ["ok"]);
    let change = &env.log_rows("group_change")[0].2;
    assert_eq!(change["group"], g.as_str());
    assert_eq!(change["from"], "Readers");
    assert_eq!(change["to"], "Readers 2");
    assert_eq!(change["added"], json!([env.lee.id]));
}

// ------------------------------------------------------------ fix round 1

/// Review I1: with roles left out of the rule, demoting a manager leaves
/// nothing broken; and a group edit weighs only the courses the group
/// touches, so a course broken some other way can't block it.
#[tokio::test(flavor = "multi_thread")]
async fn roles_never_break_the_rule_and_group_edits_stay_local() {
    let env = Env::new();
    env.import().await;
    let staffer = env.user("staffer", &[UserRole::Learner, UserRole::Facilitator]);
    let (status, _) = env.hide_from_all_but(&[&env.kim]).await;
    assert_eq!(status, StatusCode::OK);
    // The probe the review ran: refused at the assignment now.
    let (status, v) = env
        .assign(
            &env.ada,
            json!({"course": ID, "targets": [{"user": staffer.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    // Allowed to see it, then demoted: still fine, and still assigned.
    let (status, _) = env.hide_from_all_but(&[&env.kim, &staffer]).await;
    assert_eq!(status, StatusCode::OK);
    env.assign_ok(&[&staffer], json!({})).await;
    env.server()
        .accounts
        .set_roles(&staffer.id, &[UserRole::Learner])
        .unwrap();
    assert_eq!(env.assigned(&staffer).await["assigned"][0]["course"], ID);
    let (status, v) = env.hide_from_all_but(&[&env.kim]).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("staffer"), "{v}");

    // Break larch behind the store's back (a rule hiding it from Kim, who
    // is assigned it): an unrelated group's edits still go through.
    env.assign_ok(&[&env.kim], json!({})).await;
    let conn = rusqlite::Connection::open(env.data.join("progress.db")).unwrap();
    conn.execute(
        "UPDATE cm_courses SET visibility_json = ?2 WHERE id = ?1",
        rusqlite::params![ID, json!({"mode": "only", "targets": []}).to_string()],
    )
    .unwrap();
    let other = env.group("Other", &[&env.lee]).await;
    let (status, v) = env
        .patch_group(&other, json!({"remove": [env.lee.id]}))
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (status, v) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{other}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

/// Review I2: removing a course removes its live assignments, in the same
/// transaction; a re-import doesn't revive them, and a group named only
/// by them can go.
#[tokio::test(flavor = "multi_thread")]
async fn removing_a_course_removes_its_assignments() {
    let env = Env::new();
    env.import().await;
    let g = env.group("Crew", &[&env.kim]).await;
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"group": g}], "due_on": "2026-01-01"}),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{v}");
    env.assign_ok(&[&env.lee], json!({})).await;
    let (status, v) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/courses/{ID}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let (_, list) = env.get("/api/manage/assignments", &env.fay).await;
    assert_eq!(list["assignments"], json!([]), "{list}");
    let rows = env.log_rows("remove");
    assert_eq!(
        rows.last().unwrap().2["assignments_removed"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let (status, v) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{g}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // Restored by a re-import: nothing comes back.
    env.import().await;
    for u in [&env.lee, &env.kim] {
        assert_eq!(
            env.assigned(u).await["assigned"],
            json!([]),
            "{}",
            u.username
        );
    }
    let (_, detail) = env
        .get(&format!("/api/manage/courses/{ID}"), &env.fay)
        .await;
    assert_eq!(detail["assignments"], json!({"people": 0, "groups": 0}));
}

/// Review M1: a disabled account can't be assigned a course or join a
/// group (422).
#[tokio::test(flavor = "multi_thread")]
async fn disabled_accounts_refused() {
    let env = Env::new();
    env.import().await;
    let gone = env.user("gone", &[UserRole::Learner]);
    env.server().accounts.set_disabled(&gone.id, true).unwrap();
    let (status, v) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": gone.id}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert!(v["error"].as_str().unwrap().contains("gone"), "{v}");
    let g = env.group("Crew", &[]).await;
    let (status, v) = env.patch_group(&g, json!({"add": [gone.id]})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    // Event tables' ids are no accounts at all.
    let (status, _) = env
        .assign(
            &env.fay,
            json!({"course": ID, "targets": [{"user": "team:x"}]}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// Review M3: when an update drops a chapter an assignment covers, it
/// says so (`chapters_missing`) instead of counting 0 of 0, and stays due.
#[tokio::test(flavor = "multi_thread")]
async fn missing_chapters_are_reported() {
    let env = Env::new();
    env.import().await;
    let a = env
        .assign_ok(
            &[&env.lee],
            json!({"chapters": ["02-more"], "due_on": "2026-11-01"}),
        )
        .await;
    // 1.1.0 renames 02-more to 02-extra.
    let renamed: Files = larch("1.1.0")
        .into_iter()
        .map(|(p, b)| (p.replace("02-more/", "02-extra/"), b))
        .collect();
    let body = Some(("application/zip", zip_course(&format!("{ID}/"), &renamed)));
    let (status, bytes) = env
        .call(
            Method::POST,
            "/api/manage/courses/upload",
            Some(&env.fay),
            body,
        )
        .await;
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(status, StatusCode::ACCEPTED, "{v}");
    let job: Job = env
        .server()
        .jobs
        .wait(v["job"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(job.state, JobState::Done, "{job:#?}");
    let set = env.state.modules.snapshot();
    let m = set.modules.iter().find(|m| m.id == ID).unwrap();
    assert_eq!(m.version, "1.1.0");

    let p = env.progress(&a[0]).await;
    assert_eq!(p[0]["status"], "chapters_missing", "{p:?}");
    assert_eq!(p[0]["missing_chapters"], json!(["02-more"]));
    let mine = env.assigned(&env.lee).await;
    assert_eq!(mine["assigned"][0]["status"], "chapters_missing", "{mine}");
    assert_eq!(mine["due"].as_array().unwrap().len(), 1, "{mine}");
    // Re-scoping to a chapter that exists clears it.
    let path = format!("/api/manage/assignments/{}", a[0]);
    let (status, _) = env
        .json(
            Method::PATCH,
            &path,
            &env.fay,
            Some(json!({"chapters": ["02-extra"]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.progress(&a[0]).await[0]["status"], "not_started");
}

/// Controller ruling: a removed group's name is free again.
#[tokio::test(flavor = "multi_thread")]
async fn removed_group_name_reusable() {
    let env = Env::new();
    let first = env.group("Readers", &[]).await;
    let other = env.group("Writers", &[]).await;
    let (status, _) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{first}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let again = env.group("readers", &[]).await;
    assert_ne!(again, first);
    // A live group's name is still taken; a removed one's can be renamed onto.
    let (status, _) = env.patch_group(&other, json!({"name": "READERS"})).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{again}"),
            &env.fay,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, v) = env.patch_group(&other, json!({"name": "Readers"})).await;
    assert_eq!(status, StatusCode::OK, "{v}");
}
