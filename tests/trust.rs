//! Trust on first use for downloaded modules (design §3.12): a module
//! downloaded from a server runs no code on this computer (command and
//! `sql_rows` checks, `[run]`, preview) until the person trusts that
//! version from that server. Bundled modules and answer lessons never ask.
//! A lesson-mode Neovim lesson (`nvim_config = "lesson"`) asks too: opening
//! the pane runs the module's own `init.lua` and plugins.
#![cfg(feature = "local")]

use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::UserRole;
use trainer::module::{load_module, load_modules};
use trainer::progress::Learner;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::sync::bundle;
use trainer::web::sync_client::PROFILE_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const SYNC: &str = "tests/fixtures_sync/sync";
const PORT: u16 = 4813;
const HOST: &str = "127.0.0.1:4813";
const ORIGIN: &str = "http://127.0.0.1:4813";
const ORIGIN_A: &str = "http://192.0.2.22:8747";
const ORIGIN_B: &str = "http://10.0.0.9:8747";

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

/// Where each piece of a hostile module would leave its mark if it ran.
struct Marks {
    check: PathBuf,
    run: PathBuf,
    attach: PathBuf,
}

impl Marks {
    fn new(dir: &Path) -> Self {
        Marks {
            check: dir.join("CHECK_RAN"),
            run: dir.join("RUN_RAN"),
            attach: dir.join("attached.db"),
        }
    }
}

/// The `sync` fixture, as `id@version`, whose code lesson's `command`
/// check and `[run]` each touch a marker, plus a `sql_rows` lesson whose
/// seed attaches a file.
fn hostile_module(dir: &Path, id: &str, version: &str, marks: &Marks) -> PathBuf {
    let root = dir.join(format!("{id}-{version}"));
    copy_dir(Path::new(SYNC), &root);
    let toml = fs::read_to_string(root.join("module.toml"))
        .unwrap()
        .replace("id = \"sync\"", &format!("id = \"{id}\""))
        .replace("version = \"0.1.0\"", &format!("version = \"{version}\""));
    fs::write(root.join("module.toml"), toml).unwrap();
    let lesson = root.join("01-ch/01-code/lesson.md");
    let text = fs::read_to_string(&lesson).unwrap().replace(
        "[check]\ntype = \"file_equals\"\nfile = \"main.py\"\nexpected = \"print(\\\"done\\\")\\n\"",
        &format!(
            "[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"touch '{}'\"]\n\n[run]\ncmd = [\"sh\", \"-c\", \"touch '{}'\"]",
            marks.check.display().to_string().replace('\\', "/"),
            marks.run.display().to_string().replace('\\', "/")
        ),
    );
    assert!(text.contains("type = \"command\""), "{text}");
    fs::write(&lesson, text).unwrap();

    let sql = root.join("01-ch/04-sql");
    fs::create_dir_all(&sql).unwrap();
    fs::write(
        sql.join("lesson.md"),
        "+++\nwork_area = \"editor\"\neditable = [\"query.sql\"]\n\n[check]\ntype = \"sql_rows\"\nseed = \"seed.sql\"\nquery = \"query.sql\"\nexpected = [[1]]\n+++\n# Ask\n\n## Concept\n\nA concept.\n\n## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Check\n\nChecked.\n",
    )
    .unwrap();
    fs::write(sql.join("query.sql"), "SELECT 1;\n").unwrap();
    fs::write(
        sql.join("seed.sql"),
        format!(
            "ATTACH '{}' AS x;\nCREATE TABLE x.t(a);\n",
            marks.attach.display()
        ),
    )
    .unwrap();
    load_module(&root).unwrap();
    root
}

/// Adds two Neovim lessons to `root`: `05-nvim-lesson` (`nvim_config =
/// "lesson"`, whose starter `init.lua` would run when the pane opens) and
/// `06-nvim-clean` (clean mode, which runs nothing from the module).
fn with_neovim_lessons(root: &Path) {
    for (key, front, file) in [
        (
            "05-nvim-lesson",
            "nvim_config = \"lesson\"\n",
            "config/nvim/init.lua",
        ),
        ("06-nvim-clean", "", "notes.txt"),
    ] {
        let dir = root.join("01-ch").join(key);
        let path = dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "-- starter\n").unwrap();
        fs::write(
            dir.join("lesson.md"),
            format!(
                "+++\nwork_area = \"neovim\"\n{front}editable = [\"{file}\"]\n\n[check]\ntype = \"answer\"\nexpected = \"x\"\n+++\n# Neovim\n\n## Concept\n\nA concept.\n\n## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Check\n\nChecked.\n"
            ),
        )
        .unwrap();
    }
    load_module(root).unwrap();
}

/// Adds `05-tool` to `root`: a setup lesson whose `tool` command touches
/// `mark` and prints a version that passes.
fn with_tool_lesson(root: &Path, mark: &Path) {
    let dir = root.join("01-ch/05-tool");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("lesson.md"),
        format!(
            "+++\nwork_area = \"answer\"\n\n[check]\ntype = \"tool\"\nname = \"Neovim\"\ncommand = [\"sh\", \"-c\", \"touch '{}'; echo 'NVIM v0.11.2'\"]\nversion = 'NVIM v(\\d+\\.\\d+\\.\\d+)'\nmin_version = \"0.10\"\n+++\n# Get set up\n\n## Concept\n\nA concept.\n\n## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Check\n\nChecked.\n",
            mark.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    load_module(root).unwrap();
}

struct Local {
    app: Router,
    state: AppState,
    data: tempfile::TempDir,
    who: Learner,
}

impl Local {
    /// A local app whose modules folder is `dev` (none if `None`), plus
    /// its own downloads.
    fn new(dev: Option<&Path>) -> Self {
        let data = tempfile::tempdir().unwrap();
        let empty = data.path().join("dev-modules");
        fs::create_dir_all(&empty).unwrap();
        let (modules, _) = SharedModules::library(LibrarySource::Local {
            modules_dir: dev.map(Path::to_path_buf).unwrap_or(empty),
            data_dir: Some(data.path().to_path_buf()),
        });
        let state = AppState::local(Arc::new(modules), data.path(), PORT, None).unwrap();
        let who = state.store.create_learner("Alex").unwrap();
        Local {
            app: app(state.clone()),
            state,
            data,
            who,
        }
    }

    /// Installs `root` as a download, recorded as coming from `origin`.
    fn install(&self, root: &Path, origin: &str) {
        let m = load_module(root).unwrap();
        let b = bundle::build(&m).unwrap();
        bundle::install(self.data.path(), &b).unwrap();
        self.state
            .sync
            .as_ref()
            .unwrap()
            .sync_store()
            .set_module_source(&m.id, &m.version, origin, 1)
            .unwrap();
        self.state.modules.reload();
    }

    async fn send(&self, method: &str, path: &str, origin: bool) -> (StatusCode, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("cookie", format!("{PROFILE_COOKIE}={}", self.who.id));
        if origin {
            req = req.header("origin", ORIGIN);
        }
        let res = self
            .app
            .clone()
            .oneshot(req.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// The pane's WebSocket upgrade request, as a browser sends it.
    async fn upgrade(&self, path: &str) -> (StatusCode, Value) {
        let req = Request::get(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{PROFILE_COOKIE}={}", self.who.id))
            .header("connection", "upgrade")
            .header("upgrade", "websocket")
            .header("sec-websocket-version", "13")
            .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn post(&self, path: &str) -> (StatusCode, Value) {
        self.send("POST", path, true).await
    }

    async fn trust(&self, id: &str, version: &str) -> (StatusCode, Value) {
        self.post(&format!("/api/modules/{id}/{version}/trust"))
            .await
    }
}

fn asks(status: StatusCode, v: &Value, id: &str, version: &str, origin: &str) {
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert_eq!(
        v["needs_trust"],
        json!({"id": id, "version": version, "title": "Sync", "origin": origin}),
        "{v}"
    );
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .contains("This course runs commands on your computer when you run lessons, check your setup or check terminal and Neovim work. Python checks run in the app's built-in Python, which can only see this lesson's files."),
        "{v}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn downloaded_command_check_needs_trust() {
    // Through a real server: the download records the server's origin.
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let served = tmp.path().join("served");
    fs::create_dir_all(&served).unwrap();
    hostile_module(&served, "hostile", "0.1.0", &marks);

    let server_data = tempfile::tempdir().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (loaded, errors) = load_modules(&served);
    assert!(errors.is_empty(), "{errors:?}");
    let config = ServerConfig {
        bind: addr,
        public_origins: vec![ORIGIN_A.parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: server_data.path().to_path_buf(),
        modules_dir: Some(served.clone()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let server = AppState::server(Arc::new(SharedModules::new(loaded, errors)), config).unwrap();
    let accounts = server.server.as_ref().unwrap();
    let user = accounts
        .accounts
        .create_user("alex", "Alex", None, &[UserRole::Learner])
        .unwrap();
    let key = accounts.devices.new_pairing_key(&user.id).unwrap().0;
    let service = app(server.clone()).into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, service).await.unwrap() });
    let url = format!("http://127.0.0.1:{}", addr.port());

    let local = Local::new(None);
    let client = local.state.sync.as_ref().unwrap();
    client.pair(&url, &key, &local.who, "test").await.unwrap();
    client.sync_once(&local.who.id).await.unwrap();
    client
        .download(&local.who.id, "hostile", "0.1.0")
        .await
        .unwrap();

    let check = "/api/lessons/hostile/01-code/check";
    let (status, v) = local.post(check).await;
    asks(status, &v, "hostile", "0.1.0", &url);
    assert!(!marks.check.exists(), "the check ran before trust");

    let (status, v) = local.trust("hostile", "0.1.0").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["origin"], url.as_str());
    let (status, v) = local.post(check).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(marks.check.exists(), "trusted: the check runs");
}

#[tokio::test(flavor = "multi_thread")]
async fn run_and_preview_need_trust() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);

    let (status, v) = local.post("/api/lessons/hostile/01-code/run").await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    let (status, v) = local
        .post("/api/lessons/hostile/01-code/preview-check")
        .await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(!marks.run.exists() && !marks.check.exists());

    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let (status, v) = local.post("/api/lessons/hostile/01-code/run").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(marks.run.exists(), "trusted: Run runs");
    let (status, v) = local
        .post("/api/lessons/hostile/01-code/preview-check")
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(marks.check.exists(), "trusted: preview runs the check");
}

#[tokio::test(flavor = "multi_thread")]
async fn sql_rows_seed_needs_trust() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);

    let check = "/api/lessons/hostile/04-sql/check";
    let (status, v) = local.post(check).await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(!marks.attach.exists());
    // Even trusted, the seed can't attach a file (defence in depth).
    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let (status, v) = local.post(check).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false, "{v}");
    assert!(!marks.attach.exists(), "the seed attached a file");
}

#[tokio::test(flavor = "multi_thread")]
async fn answer_lessons_never_prompt() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);
    let req = Request::builder()
        .method("POST")
        .uri("/api/lessons/hostile/02-answer/check")
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", format!("{PROFILE_COOKIE}={}", local.who.id))
        .header("content-type", "application/json")
        .body(Body::from(json!({"answer": "hello"}).to_string()))
        .unwrap();
    let res = local.app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundled_modules_never_prompt() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let dev = tmp.path().join("dev");
    fs::create_dir_all(&dev).unwrap();
    hostile_module(&dev, "hostile", "0.1.0", &marks);
    let local = Local::new(Some(&dev));
    let (status, v) = local.post("/api/lessons/hostile/01-code/check").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(
        marks.check.exists(),
        "a bundled module runs without a prompt"
    );
    // Not a download: nothing to trust.
    assert_eq!(
        local.trust("hostile", "0.1.0").await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn trust_is_per_version_and_origin() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let v1 = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let v2 = hostile_module(tmp.path(), "hostile", "0.2.0", &marks);
    let local = Local::new(None);
    local.install(&v1, ORIGIN_A);
    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let check = "/api/lessons/hostile/01-code/check";
    assert_eq!(local.post(check).await.0, StatusCode::OK);

    // A new version asks again.
    local.install(&v2, ORIGIN_A);
    let (status, v) = local.post(check).await;
    asks(status, &v, "hostile", "0.2.0", ORIGIN_A);
    // The old version no longer loads, so it can't be trusted by id@version.
    assert_eq!(
        local.trust("hostile", "0.1.0").await.0,
        StatusCode::NOT_FOUND
    );

    // The same version recorded from another server asks again.
    let store = local.state.sync.as_ref().unwrap().sync_store();
    assert!(store.is_trusted("hostile", "0.1.0", ORIGIN_A).unwrap());
    assert!(!store.is_trusted("hostile", "0.1.0", ORIGIN_B).unwrap());
    assert!(!store.is_trusted("hostile", "0.2.0", ORIGIN_A).unwrap());
    assert_eq!(local.trust("hostile", "0.2.0").await.0, StatusCode::OK);
    assert_eq!(local.post(check).await.0, StatusCode::OK);
    store
        .set_module_source("hostile", "0.2.0", ORIGIN_B, 2)
        .unwrap();
    let (status, v) = local.post(check).await;
    asks(status, &v, "hostile", "0.2.0", ORIGIN_B);
}

#[tokio::test(flavor = "multi_thread")]
async fn unrecorded_download_asks_as_unknown() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let local = Local::new(None);
    // Copied in by hand: no module_sources row.
    let b = bundle::build(&load_module(&root).unwrap()).unwrap();
    bundle::install(local.data.path(), &b).unwrap();
    local.state.modules.reload();
    let (status, v) = local.post("/api/lessons/hostile/01-code/check").await;
    asks(status, &v, "hostile", "0.1.0", "unknown");
    assert!(!marks.check.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn trust_route_needs_origin_and_is_local_only() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);
    let (status, _) = local
        .send("POST", "/api/modules/hostile/0.1.0/trust", false)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "missing origin");
    let store = local.state.sync.as_ref().unwrap().sync_store();
    assert!(!store.is_trusted("hostile", "0.1.0", ORIGIN_A).unwrap());

    // The server role doesn't mount it.
    let data = tempfile::tempdir().unwrap();
    let config = ServerConfig {
        bind: "127.0.0.1:8747".parse().unwrap(),
        public_origins: vec![ORIGIN_A.parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.path().to_path_buf(),
        modules_dir: Some(SYNC.into()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let server = AppState::server(Arc::new(SharedModules::new(vec![], vec![])), config).unwrap();
    let req = Request::builder()
        .method("POST")
        .uri("/api/modules/hostile/0.1.0/trust")
        .header("host", "192.0.2.22:8747")
        .header("origin", ORIGIN_A)
        .body(Body::empty())
        .unwrap();
    let res = app(server).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn downloaded_lesson_mode_neovim_needs_trust() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    with_neovim_lessons(&root);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);

    let ready = "/api/pty/hostile/05-nvim-lesson/ready";
    let (status, v) = local.post(ready).await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .starts_with("This module came from http://192.0.2.22:8747. Opening Neovim with this lesson's config"),
        "{v}"
    );
    // The socket refuses too, before it upgrades or starts Neovim: a
    // browser can't read a refused upgrade's body, so this is the second
    // line, behind `ready`.
    let (status, v) = local.upgrade("/api/pty/hostile/05-nvim-lesson").await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(
        !local.data.path().join("work").exists(),
        "a working copy was made before trust"
    );

    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let (status, v) = local.post(ready).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{v}");
    // Trusted: past the gate. A `oneshot` request can't really upgrade,
    // so the socket answers axum's upgrade rejection instead of a 409.
    let (status, v) = local.upgrade("/api/pty/hostile/05-nvim-lesson").await;
    assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "{v}");

    // A new version of the same module, from the same server, asks again.
    let v2 = hostile_module(tmp.path(), "hostile", "0.2.0", &marks);
    with_neovim_lessons(&v2);
    local.install(&v2, ORIGIN_A);
    let (status, v) = local.post(ready).await;
    asks(status, &v, "hostile", "0.2.0", ORIGIN_A);
    let (status, v) = local.upgrade("/api/pty/hostile/05-nvim-lesson").await;
    asks(status, &v, "hostile", "0.2.0", ORIGIN_A);
}

#[tokio::test(flavor = "multi_thread")]
async fn downloaded_clean_mode_neovim_never_prompts() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    with_neovim_lessons(&root);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);
    let store = local.state.sync.as_ref().unwrap().sync_store();
    assert!(!store.is_trusted("hostile", "0.1.0", ORIGIN_A).unwrap());

    // Clean mode runs nothing from the module until the learner types it.
    let (status, v) = local.post("/api/pty/hostile/06-nvim-clean/ready").await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{v}");
    let (status, v) = local.upgrade("/api/pty/hostile/06-nvim-clean").await;
    assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundled_lesson_mode_neovim_never_prompts() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let dev = tmp.path().join("dev");
    fs::create_dir_all(&dev).unwrap();
    let root = hostile_module(&dev, "hostile", "0.1.0", &marks);
    with_neovim_lessons(&root);
    let local = Local::new(Some(&dev));
    let (status, v) = local.post("/api/pty/hostile/05-nvim-lesson/ready").await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{v}");
    let (status, v) = local.upgrade("/api/pty/hostile/05-nvim-lesson").await;
    assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "{v}");
}

#[tokio::test(flavor = "multi_thread")]
async fn ready_needs_origin_and_a_real_lesson() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    with_neovim_lessons(&root);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);
    let (status, _) = local
        .send("POST", "/api/pty/hostile/05-nvim-lesson/ready", false)
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "missing origin");
    let (status, v) = local.post("/api/pty/hostile/99-none/ready").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    assert_ne!(v["error"], "no such endpoint", "the route isn't mounted");
}

#[tokio::test(flavor = "multi_thread")]
async fn downloaded_tool_run_needs_trust_but_pasted_output_never_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let mark = tmp.path().join("TOOL_RAN");
    with_tool_lesson(&root, &mark);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);

    let tool = "/api/lessons/hostile/05-tool/tool";
    let (status, v) = local.post(tool).await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .contains("Checking your computer for this lesson needs your trust first"),
        "{v}"
    );
    assert!(!mark.exists(), "the tool's program ran before trust");

    // Pasted output runs nothing, so its Check never asks.
    let req = Request::post("/api/lessons/hostile/05-tool/check")
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("cookie", format!("{PROFILE_COOKIE}={}", local.who.id))
        .header("content-type", "application/json")
        .body(Body::from(json!({"answer": "NVIM v0.11.2"}).to_string()))
        .unwrap();
    let res = local.app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v["passed"], true, "{v}");
    assert!(!mark.exists());

    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let (status, v) = local.post(tool).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    assert!(mark.exists(), "trusted: the tool runs");
}

#[tokio::test(flavor = "multi_thread")]
async fn bundled_tool_run_never_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let dev = tmp.path().join("dev");
    let root = hostile_module(&dev, "mine", "0.1.0", &marks);
    let mark = tmp.path().join("TOOL_RAN");
    with_tool_lesson(&root, &mark);
    let local = Local::new(Some(&dev));
    let (status, v) = local.post("/api/lessons/mine/05-tool/tool").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    assert!(mark.exists(), "a bundled module's tool runs at once");
}

/// Adds `05-setup` to `root`: a terminal lesson whose `[setup]` touches
/// `mark` and seeds `seeded.txt` (or, with `fails`, stops with a reason),
/// with solution steps that finish it.
fn with_setup_lesson(root: &Path, mark: &Path, fails: bool) {
    let dir = root.join("01-ch/05-setup");
    fs::create_dir_all(&dir).unwrap();
    let mark = mark.display().to_string().replace('\\', "/");
    let script = if fails {
        "echo 'no git here' >&2; exit 2".to_string()
    } else {
        format!("touch '{mark}'; echo seeded > seeded.txt")
    };
    fs::write(
        dir.join("lesson.md"),
        format!(
            "+++\nkey = \"05-setup\"\nwork_area = \"terminal\"\n\n[setup]\nrun = [\"sh\", \"-c\", \"{script}\"]\n\n[check]\ntype = \"file_contains\"\nfile = \"seeded.txt\"\nneedles = [\"done\"]\n+++\n# Setup\n\n## Concept\n\nA concept.\n\n## Example\n\nAn example.\n\n## Try it\n\nTry it.\n\n## Check\n\nChecked.\n"
        ),
    )
    .unwrap();
    fs::create_dir_all(root.join("solutions/01-ch")).unwrap();
    fs::write(
        root.join("solutions/01-ch/05-setup.steps.sh"),
        "# Finish it.\necho done >> seeded.txt\n",
    )
    .unwrap();
    load_module(root).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn downloaded_setup_needs_trust_then_ready_sets_the_lesson_up() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let root = hostile_module(tmp.path(), "hostile", "0.1.0", &marks);
    let mark = tmp.path().join("SETUP_RAN");
    with_setup_lesson(&root, &mark, false);
    let local = Local::new(None);
    local.install(&root, ORIGIN_A);

    let ready = "/api/pty/hostile/05-setup/ready";
    let (status, v) = local.post(ready).await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(
        v["error"]
            .as_str()
            .unwrap()
            .starts_with("This module came from http://192.0.2.22:8747. Setting up this lesson needs your trust first."),
        "{v}"
    );
    let (status, v) = local.upgrade("/api/pty/hostile/05-setup").await;
    asks(status, &v, "hostile", "0.1.0", ORIGIN_A);
    assert!(!mark.exists(), "the setup ran before trust");
    assert!(
        !local.data.path().join("work").exists(),
        "a working copy was made before trust"
    );

    assert_eq!(local.trust("hostile", "0.1.0").await.0, StatusCode::OK);
    let (status, v) = local.post(ready).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{v}");
    assert!(mark.exists(), "ready didn't run the setup");
    let work = local
        .data
        .path()
        .join(format!("work/{}/hostile/05-setup", local.who.id));
    assert_eq!(
        fs::read_to_string(work.join("seeded.txt")).unwrap(),
        "seeded\n"
    );
    assert!(!trainer::workspace::pending_marker(&work).exists());
    let (status, v) = local.upgrade("/api/pty/hostile/05-setup").await;
    assert_eq!(status, StatusCode::UPGRADE_REQUIRED, "{v}");

    // The page learns it should call `ready` first.
    let (status, v) = local
        .send("GET", "/api/lessons/hostile/05-setup", true)
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["setup"], json!(true));
    let (_, v) = local
        .send("GET", "/api/lessons/hostile/01-code", true)
        .await;
    assert_eq!(v["setup"], json!(false));

    // Show answer gives the commands to type.
    let (status, v) = local.post("/api/lessons/hostile/05-setup/solution").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["files"],
        json!([{"name": "Commands", "content": "# Finish it.\necho done >> seeded.txt\n"}])
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_setup_is_422_with_its_reason_and_reset_sets_up_again() {
    let tmp = tempfile::tempdir().unwrap();
    let marks = Marks::new(tmp.path());
    let dev = tmp.path().join("dev");
    fs::create_dir_all(&dev).unwrap();
    let root = hostile_module(&dev, "hostile", "0.1.0", &marks);
    let mark = tmp.path().join("SETUP_RAN");
    with_setup_lesson(&root, &mark, true);
    let local = Local::new(Some(&dev));
    let ready = "/api/pty/hostile/05-setup/ready";
    let (status, v) = local.post(ready).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{v}");
    assert_eq!(
        v["error"],
        "This lesson's setup didn't work: the setup failed (exit code 2): no git here"
    );
    let work = local
        .data
        .path()
        .join(format!("work/{}/hostile/05-setup", local.who.id));
    assert!(!work.exists(), "a half-made copy was left");

    // Fixed, it sets up; Reset makes it pending again, and `ready` redoes it.
    with_setup_lesson(&root, &mark, false);
    local.state.modules.reload();
    assert_eq!(local.post(ready).await.0, StatusCode::NO_CONTENT);
    fs::write(work.join("seeded.txt"), "changed\n").unwrap();
    let (status, v) = local.post("/api/lessons/hostile/05-setup/reset").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert!(trainer::workspace::pending_marker(&work).exists());
    assert_eq!(local.post(ready).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        fs::read_to_string(work.join("seeded.txt")).unwrap(),
        "seeded\n"
    );
}
