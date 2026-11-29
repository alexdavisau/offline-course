//! Plan 2e.1: the deployable server ships with no courses. `serve` starts
//! with an empty library and no `--modules`; `trainer pack` writes module
//! folders as one package the import takes; and a server that used to
//! bundle the repo's modules keeps every learner's progress, working
//! files, assignments and kept event boards when it restarts without them
//! and the same courses are imported (no data migration).

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{ManualClock, SystemClock, User, UserRole};
#[cfg(feature = "sandbox")]
use trainer::courses::vet;
use trainer::courses::vet::{Job, JobState, Outcome};
#[cfg(feature = "sandbox")]
use trainer::courses::Origin;
use trainer::courses::{pack, package, CourseStore};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.0.2.22:8747";
const ORIGIN: &str = "http://192.0.2.22:8747";
const BIN: &str = env!("CARGO_BIN_EXE_trainer");

/// The ids of the repo's modules, from the folders in `modules/`, sorted.
fn repo_ids() -> Vec<String> {
    let mut ids: Vec<String> = repo_modules()
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    ids.sort();
    ids
}

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// Every module folder in the repo's `modules/`, in name order.
fn repo_modules() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(repo("modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs
}

/// The package of every repo module, made once per test binary.
fn library_zip() -> Vec<u8> {
    use std::sync::OnceLock;
    static ZIP: OnceLock<Vec<u8>> = OnceLock::new();
    ZIP.get_or_init(|| {
        pack::pack(&repo_modules())
            .unwrap_or_else(|e| panic!("{e}"))
            .zip
    })
    .clone()
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_tree(&e.path(), &dest);
        } else {
            std::fs::copy(e.path(), dest).unwrap();
        }
    }
}

// ------------------------------------------------------------------ pack

/// `trainer pack modules/* --out …` writes one package of every repo module
/// modules that the package reader takes as it is: no file skipped, no
/// `__pycache__` or `.DS_Store`, and the same bytes every time.
#[test]
fn pack_writes_the_repo_library_as_one_package() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("library.zip");
    let o = Command::new(BIN)
        .arg("pack")
        .args(repo_modules())
        .arg("--out")
        .arg(&out)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(o.status.success(), "{text}");
    assert!(
        text.starts_with(&format!("packed {} courses (", repo_modules().len())),
        "{text}"
    );
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(bytes, library_zip(), "pack is deterministic");

    let p = package::read(&bytes).unwrap_or_else(|d| panic!("{d:?}"));
    assert!(p.skipped.is_empty(), "{:?}", p.skipped);
    let mut ids: Vec<&str> = p.bundles.iter().map(|b| b.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(ids, repo_ids());
    for b in &p.bundles {
        assert_eq!(b.folder, b.id);
        assert!(b.skipped.is_empty(), "{}: {:?}", b.id, b.skipped);
        for (path, _) in &b.files {
            assert!(
                !path.contains("__pycache__") && !path.ends_with(".DS_Store"),
                "{}: {path}",
                b.id
            );
        }
    }
}

/// Junk the reader would skip is left out; a folder that fails `validate`
/// or holds a symbolic link writes nothing.
#[test]
fn pack_leaves_out_junk_and_refuses_what_import_would() {
    let tmp = tempfile::tempdir().unwrap();
    let course = tmp.path().join("greet");
    copy_tree(&repo("tests/fixtures_courses/greet"), &course);
    std::fs::write(course.join(".DS_Store"), b"\0\0").unwrap();
    std::fs::create_dir_all(course.join("_lib/__pycache__")).unwrap();
    std::fs::write(course.join("_lib/__pycache__/x.cpython-312.pyc"), b"\0").unwrap();
    let out = tmp.path().join("greet.zip");
    trainer::courses::pack::pack_to(std::slice::from_ref(&course), &out)
        .unwrap_or_else(|e| panic!("{e}"));
    let p = package::read(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!(p.bundles.len(), 1);
    assert!(
        p.bundles[0].skipped.is_empty(),
        "{:?}",
        p.bundles[0].skipped
    );
    assert!(p.bundles[0]
        .files
        .iter()
        .all(|(f, _)| !f.contains("__pycache__") && !f.contains(".DS_Store")));

    // A module.toml the loader refuses: nothing written.
    let broken = tmp.path().join("broken");
    copy_tree(&course, &broken);
    let toml = std::fs::read_to_string(broken.join("module.toml")).unwrap();
    std::fs::write(
        broken.join("module.toml"),
        format!("{toml}colour = \"red\"\n"),
    )
    .unwrap();
    let bad_out = tmp.path().join("broken.zip");
    let o = Command::new(BIN)
        .args(["pack"])
        .arg(&broken)
        .arg("--out")
        .arg(&bad_out)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(!o.status.success());
    assert!(err.contains("doesn't validate"), "{err}");
    assert!(!bad_out.exists());

    // An --out inside a module folder: refused, nothing written.
    for inside in [course.join("greet.zip"), course.join("_lib/greet.zip")] {
        let e =
            trainer::courses::pack::pack_to(std::slice::from_ref(&course), &inside).unwrap_err();
        assert!(e.contains("inside the module folder"), "{e}");
        assert!(!inside.exists());
    }

    // The same id twice.
    let e = pack::pack(&[course.clone(), course.clone()]).unwrap_err();
    assert!(e.contains("given twice"), "{e}");

    // A symbolic link.
    #[cfg(unix)]
    {
        let linked = tmp.path().join("linked");
        copy_tree(&course, &linked);
        std::os::unix::fs::symlink("/etc/hosts", linked.join("hosts")).unwrap();
        let e = pack::pack(&[linked]).unwrap_err();
        assert!(e.contains("symbolic link"), "{e}");
    }
}

// ---------------------------------------------------------------- server

/// A server-role app on `data`, as `serve` builds one: the `--modules`
/// folder `modules` (`None`, as deployed), then the imports.
struct Env {
    state: AppState,
    app: Router,
    log: Arc<Mutex<Vec<String>>>,
}

impl Env {
    fn start(data: &Path, modules: Option<PathBuf>, clock: Arc<ManualClock>) -> Self {
        std::fs::create_dir_all(data).unwrap();
        let store =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (shared, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: modules.clone(),
            data_dir: data.to_path_buf(),
            courses: store,
        });
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.to_path_buf(),
            modules_dir: modules,
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let log = Arc::new(Mutex::new(Vec::new()));
        let sink = log.clone();
        let hooks = ServerHooks {
            clock,
            log: Arc::new(move |line| sink.lock().unwrap().push(line)),
            ..ServerHooks::default()
        };
        let state = AppState::server_with(Arc::new(shared), config, hooks).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        Env { state, app, log }
    }

    fn server(&self) -> &trainer::server::ServerState {
        self.state.server.as_deref().unwrap()
    }

    fn user(&self, name: &str, roles: &[UserRole]) -> User {
        self.server()
            .accounts
            .create_user(name, name, None, roles)
            .unwrap()
    }

    /// An account made before the restart, by name.
    fn existing(&self, name: &str) -> User {
        self.server()
            .accounts
            .list()
            .unwrap()
            .into_iter()
            .find(|u| u.username == name)
            .unwrap()
    }

    fn loaded(&self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .state
            .modules
            .snapshot()
            .modules
            .iter()
            .map(|m| m.id.clone())
            .collect();
        ids.sort();
        ids
    }

    async fn raw(
        &self,
        user: &User,
        method: Method,
        path: &str,
        content_type: Option<&str>,
        body: Vec<u8>,
    ) -> (StatusCode, Value) {
        let (secret, _) = self.server().sessions.create(&user.id).unwrap();
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{SESSION_COOKIE}={secret}"));
        if let Some(t) = content_type {
            req = req.header("content-type", t);
        }
        let res = self
            .app
            .clone()
            .oneshot(req.body(Body::from(body)).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn send(
        &self,
        user: &User,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        match body {
            Some(b) => {
                self.raw(
                    user,
                    method,
                    path,
                    Some("application/json"),
                    b.to_string().into_bytes(),
                )
                .await
            }
            None => self.raw(user, method, path, None, Vec::new()).await,
        }
    }

    async fn get(&self, user: &User, path: &str) -> (StatusCode, Value) {
        self.send(user, Method::GET, path, None).await
    }

    /// Uploads `zip` as `user` (an admin) and waits for the job.
    async fn upload(&self, user: &User, zip: Vec<u8>, query: &str) -> Job {
        let (status, body) = self
            .raw(
                user,
                Method::POST,
                &format!("/api/manage/courses/upload{query}"),
                Some("application/zip"),
                zip,
            )
            .await;
        assert_eq!(status, StatusCode::ACCEPTED, "{body}");
        let job = body["job"].as_str().unwrap().to_string();
        self.server().jobs.wait(&job).await.unwrap()
    }

    async fn go(&self, fay: &User, event: &str, to: &str) {
        let (status, body) = self
            .send(
                fay,
                Method::POST,
                &format!("/api/facilitator/events/{event}/transition"),
                Some(json!({ "to": to })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{to}: {body}");
    }
}

/// Every course in `job` installed (or would be, on a dry run) with no
/// diagnostics; the ids.
fn all_installed(job: &Job) -> Vec<String> {
    assert_eq!(job.state, JobState::Done, "{job:#?}");
    let mut ids = Vec::new();
    for c in &job.report.courses {
        assert_eq!(
            c.outcome,
            Outcome::Installed,
            "{}: {:#?}",
            c.id,
            c.diagnostics
        );
        assert!(c.diagnostics.is_empty(), "{}: {:?}", c.id, c.diagnostics);
        assert!(
            c.skipped_files.is_empty(),
            "{}: {:?}",
            c.id,
            c.skipped_files
        );
        ids.push(c.id.clone());
    }
    ids.sort();
    ids
}

/// A server with no `--modules` starts empty: the library and the
/// Courses list are empty and answer 200, and nothing is reserved, so
/// the packed library vets (dry run) and installs every repo id.
#[tokio::test(flavor = "multi_thread")]
async fn an_empty_server_takes_the_packed_library() {
    let tmp = tempfile::tempdir().unwrap();
    let clock = Arc::new(ManualClock::new(SystemTime::now()));
    let env = Env::start(&tmp.path().join("data"), None, clock);
    let ada = env.user("ada", &[UserRole::Admin]);
    assert!(env.loaded().is_empty());
    let (status, list) = env.get(&ada, "/api/manage/courses").await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["courses"], json!([]));
    let (status, mods) = env.get(&ada, "/api/modules").await;
    assert_eq!(status, StatusCode::OK, "{mods}");

    let dry = env.upload(&ada, library_zip(), "?dry_run=true").await;
    assert_eq!(all_installed(&dry), repo_ids());
    assert!(env.loaded().is_empty(), "a dry run installs nothing");
    let done = env.upload(&ada, library_zip(), "").await;
    assert_eq!(all_installed(&done), repo_ids());
    assert_eq!(env.loaded(), repo_ids());
    let (_, list) = env.get(&ada, "/api/manage/courses").await;
    let rows = list["courses"].as_array().unwrap();
    assert_eq!(rows.len(), repo_ids().len());
    assert!(rows.iter().all(|r| r["kind"] == "imported"), "{list}");

    // With no `--modules` folder nothing counts as bundled, so an import's
    // visibility rule holds: hidden from a learner it doesn't name.
    let mel = env.user("mel", &[UserRole::Learner]);
    let (status, body) = env
        .send(
            &ada,
            Method::PUT,
            "/api/manage/courses/case-1/visibility",
            Some(json!({"mode": "only", "targets": [{"user": ada.id}]})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _) = env.get(&mel, "/api/modules/case-1").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = env.get(&mel, "/api/modules/case-0").await;
    assert_eq!(status, StatusCode::OK);
}

/// The same vetting inside the sandbox, as the build host runs it: every lesson
/// that can run on a server passes on its solution and fails on its
/// starter; the terminal and Neovim lessons are checked statically.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn the_packed_library_vets_in_the_sandbox() {
    use trainer::sandbox::{Sandbox, SandboxConfig};
    support::require_sqlite("the_packed_library_vets_in_the_sandbox");
    let tmp = tempfile::tempdir().unwrap();
    let clock = Arc::new(ManualClock::new(SystemTime::now()));
    let mut env = Env::start(&tmp.path().join("data"), None, clock);
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
    cfg.dev_scratch = true;
    env.state.sandbox = Some(Sandbox::new(cfg).unwrap());
    let p = package::read(&library_zip()).unwrap();
    let jobs = env.server().jobs.clone();
    let id = vet::run(&env.state, p, Origin::Upload, Some("u-admin"), true).unwrap();
    let job = jobs.wait(&id).await.unwrap();
    assert_eq!(all_installed(&job), repo_ids());
}

/// Upgrade safety on the build host: progress, working files, an assignment and a
/// kept event board recorded under a bundled id survive a restart without
/// `--modules` (the course is missing meanwhile, and nothing fails) and
/// reconnect when the same course is imported.
#[tokio::test(flavor = "multi_thread")]
async fn progress_and_boards_survive_the_move_from_bundled_to_imported() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    let clock = Arc::new(ManualClock::new(SystemTime::now()));
    const LESSON: &str = "/api/lessons/case-0/upstream-no-sql";

    // The old image: the repo's modules bundled.
    let (event, draft, kept, mel_progress, mel_answer, mel_assigned) = {
        let env = Env::start(&data, Some(repo("modules")), clock.clone());
        assert_eq!(env.loaded(), repo_ids());
        let ada = env.user("ada", &[UserRole::Admin]);
        let fay = env.user("fay", &[UserRole::Learner, UserRole::Facilitator]);
        let mel = env.user("mel", &[UserRole::Learner]);
        let tia = env.user("tia", &[UserRole::Learner]);

        // Mel's own practice: a saved answer file and a pass.
        let (status, body) = env
            .send(
                &mel,
                Method::PUT,
                &format!("{LESSON}/files/answer.txt"),
                Some(json!({ "content": "customers_v1\n" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (status, body) = env
            .send(
                &mel,
                Method::POST,
                &format!("{LESSON}/check"),
                Some(json!({ "answer": "customers_v1" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["passed"], true, "{body}");
        let (_, progress) = env.get(&mel, "/api/progress").await;
        let (status, answer) = env.get(&mel, &format!("{LESSON}/files/answer.txt")).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
        assert_eq!(answer["content"], "customers_v1", "{answer}");

        // An assignment of the bundled course.
        let (status, body) = env
            .send(
                &ada,
                Method::POST,
                "/api/manage/assignments",
                Some(json!({ "course": "case-0", "targets": [{ "user": mel.id }] })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let (status, assigned) = env.get(&mel, "/api/assigned").await;
        assert_eq!(status, StatusCode::OK, "{assigned}");

        // An event on it: Tia's table solves a clue, then the reveal and
        // the close; reading the board keeps it.
        let (status, body) = env
            .send(
                &fay,
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": "Friday case", "module_id": "case-0", "tables": 1})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let event = body["id"].as_str().unwrap().to_string();
        let team = body["teams"][0]["id"].as_str().unwrap().to_string();
        let (status, body) = env
            .send(
                &fay,
                Method::POST,
                &format!("/api/facilitator/events/{event}/members"),
                Some(json!({"user_ids": [tia.id], "team": team})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        for to in ["lobby", "running"] {
            env.go(&fay, &event, to).await;
        }
        clock.advance(std::time::Duration::from_secs(60));
        let (status, body) = env
            .send(
                &tia,
                Method::POST,
                &format!("{LESSON}/check"),
                Some(json!({ "answer": "customers_v1" })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["passed"], true, "{body}");
        clock.advance(std::time::Duration::from_secs(60));
        for to in ["revealed", "closed"] {
            env.go(&fay, &event, to).await;
        }
        let (status, board) = env
            .get(
                &fay,
                &format!("/api/facilitator/events/{event}/leaderboard"),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{board}");
        assert!(board["rows"][0]["total"].as_i64().unwrap() > 0, "{board}");
        assert!(env.server().events.final_board(&event).unwrap().is_some());
        // A draft event on it too, which can't open while it is missing.
        let (status, body) = env
            .send(
                &fay,
                Method::POST,
                "/api/facilitator/events",
                Some(json!({"title": "Next week", "module_id": "case-0", "tables": 1})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        let draft = body["id"].as_str().unwrap().to_string();
        (
            event,
            draft,
            board["rows"].clone(),
            progress,
            answer,
            assigned,
        )
    };

    // The new image: no `--modules`. The ids are missing, and nothing fails.
    let env = Env::start(&data, None, clock.clone());
    assert!(env.loaded().is_empty());
    let (ada, fay, mel) = (
        env.existing("ada"),
        env.existing("fay"),
        env.existing("mel"),
    );
    for (user, path) in [
        (&mel, "/api/modules"),
        (&mel, "/api/progress"),
        (&mel, "/api/assigned"),
        (&ada, "/api/manage/courses"),
        (&ada, "/api/manage/assignments"),
        (&fay, "/api/facilitator/events"),
    ] {
        let (status, body) = env.get(user, path).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
    }
    let (_, list) = env.get(&ada, "/api/manage/courses").await;
    assert_eq!(list["courses"], json!([]), "nothing is bundled now");
    let (status, body) = env.get(&mel, "/api/modules/case-0").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    // The kept board still reads.
    let (status, board) = env
        .get(
            &fay,
            &format!("/api/facilitator/events/{event}/leaderboard"),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{board}");
    assert_eq!(board["rows"], kept);
    // A draft on the missing course can't open, as after a rollback.
    let (status, body) = env
        .send(
            &fay,
            Method::POST,
            &format!("/api/facilitator/events/{draft}/transition"),
            Some(json!({ "to": "lobby" })),
        )
        .await;
    assert!(status.is_client_error(), "{status}: {body}");

    // Importing the same courses reconnects everything.
    let done = env.upload(&ada, library_zip(), "").await;
    assert_eq!(all_installed(&done), repo_ids());
    assert_eq!(env.loaded(), repo_ids());
    let (_, progress) = env.get(&mel, "/api/progress").await;
    assert_eq!(progress, mel_progress, "Mel's progress is as it was");
    let (status, file) = env.get(&mel, &format!("{LESSON}/files/answer.txt")).await;
    assert_eq!(status, StatusCode::OK, "{file}");
    assert_eq!(file, mel_answer, "Mel's working file is as it was");
    let (status, assigned) = env.get(&mel, "/api/assigned").await;
    assert_eq!(status, StatusCode::OK, "{assigned}");
    assert_eq!(assigned, mel_assigned, "Mel's assignment is as it was");
    assert_eq!(assigned["assigned"][0]["course"], "case-0", "{assigned}");
    assert_eq!(assigned["assigned"][0]["done"], 1, "{assigned}");
    let (status, board) = env
        .get(
            &fay,
            &format!("/api/facilitator/events/{event}/leaderboard"),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{board}");
    assert_eq!(board["rows"], kept);
    // And the draft opens on the imported course.
    env.go(&fay, &draft, "lobby").await;
    assert!(
        !env.log.lock().unwrap().iter().any(|l| l.contains("PANIC")),
        "{:?}",
        env.log.lock().unwrap()
    );
}

/// The release binary serves with no `--modules`: it starts, says it has
/// no courses, and `/healthz` is ok (with the sandbox's self-test, which
/// needs no course, when this build has one).
#[test]
fn serve_starts_with_no_courses() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::Stdio;
    let data = tempfile::tempdir().unwrap();
    let mut cmd = Command::new(BIN);
    cmd.args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path());
    #[cfg(feature = "sandbox")]
    let scratch = tempfile::tempdir().unwrap();
    #[cfg(feature = "sandbox")]
    {
        support::require_sqlite("serve_starts_with_no_courses");
        cmd.arg("--sandbox-runtime")
            .arg(support::runtime_dir())
            .arg("--sandbox-scratch")
            .arg(scratch.path())
            .args(["--sandbox-dev-scratch", "--sandbox-slots", "1"]);
    }
    let mut child = cmd.stdout(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut seen = Vec::new();
    let addr = loop {
        let Some(line) = lines.next() else {
            let _ = child.kill();
            panic!("serve ended: {seen:?}");
        };
        let line = line.unwrap();
        seen.push(line.clone());
        if let Some(rest) = line.split("listening on ").nth(1) {
            break rest.split_whitespace().next().unwrap().to_string();
        }
    };
    let get = |addr: &str| {
        let mut s = std::net::TcpStream::connect(addr).unwrap();
        write!(
            s,
            "GET /healthz HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut resp = String::new();
        let _ = s.read_to_string(&mut resp);
        resp
    };
    let resp = get(&addr);
    let _ = child.kill();
    let _ = child.wait();
    assert!(
        seen.iter()
            .any(|l| l == "loaded 0 imported courses (0 problems)"),
        "{seen:?}"
    );
    assert!(resp.starts_with("HTTP/1.1 200"), "{resp}");
    assert!(resp.contains("\"ok\":true"), "{resp}");
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Review I1: an assignment made while an id was bundled holds a new
/// import's rule to E10. An upload whose rule would hide the course from
/// its assignee is refused, naming them, on a dry run and for real; the
/// same course with no rule installs, and the assignment carries on.
#[tokio::test(flavor = "multi_thread")]
async fn a_new_imports_rule_cannot_orphan_a_bundled_era_assignment() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path().join("data");
    let clock = Arc::new(ManualClock::new(SystemTime::now()));
    {
        let env = Env::start(&data, Some(repo("modules")), clock.clone());
        let ada = env.user("ada", &[UserRole::Admin]);
        let mel = env.user("mel", &[UserRole::Learner]);
        let (status, body) = env
            .send(
                &ada,
                Method::POST,
                "/api/manage/assignments",
                Some(json!({ "course": "case-1", "targets": [{ "user": mel.id }] })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    let env = Env::start(&data, None, clock);
    let (ada, mel) = (env.existing("ada"), env.existing("mel"));
    let zip = pack::pack(&[repo("modules/case-1")]).unwrap().zip;
    let rule = json!({"mode": "only", "targets": [{"user": ada.id}]});
    let query = format!("?visibility={}", urlencode(&rule.to_string()));
    for dry in [true, false] {
        let q = if dry {
            format!("{query}&dry_run=true")
        } else {
            query.clone()
        };
        let job = env.upload(&ada, zip.clone(), &q).await;
        assert_eq!(job.state, JobState::Done, "{job:#?}");
        let c = &job.report.courses[0];
        assert_eq!(c.outcome, Outcome::Refused, "dry {dry}: {job:#?}");
        let why = c.diagnostics.join("\n");
        assert!(
            why.contains("That would hide case-1 from") && why.contains("mel"),
            "{why}"
        );
    }
    assert!(env.loaded().is_empty());
    let store = CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap();
    assert!(
        store.course("case-1").unwrap().is_none(),
        "nothing recorded"
    );
    // With no rule it installs, and Mel's assignment is there.
    let job = env.upload(&ada, zip, "").await;
    assert_eq!(all_installed(&job), ["case-1"]);
    let (_, assigned) = env.get(&mel, "/api/assigned").await;
    assert_eq!(assigned["assigned"][0]["course"], "case-1", "{assigned}");
}
