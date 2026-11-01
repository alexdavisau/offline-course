//! Plan 2e Task 9: the starter module and the schema reference, both
//! generated from `docs/AUTHORING.md` so neither can drift from it. The
//! starter passes `validate` (and `validate --sandbox`), the import's
//! package reader and vetting, and the key tables in AUTHORING list
//! exactly what the loader accepts. (`module_key_constants_match_serde`,
//! which needs the loader's private serde structs, is a unit test in
//! `src/module.rs`.)

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::accounts::{SystemClock, UserRole};
use trainer::courses::vet::{self, Job, JobState, Outcome};
use trainer::courses::{package, starter, CourseStore, Origin};
use trainer::module::{LESSON_FRONT_MATTER_KEYS, MODULE_TOML_KEYS};
use trainer::server::{ServerConfig, ServerHooks};
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";

/// The starter's files written to `<tmp>/example-course/`.
fn extracted(tmp: &Path) -> PathBuf {
    let root = tmp.join(starter::FOLDER);
    for (path, bytes) in starter::files() {
        let p = root.join(&path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, bytes).unwrap();
    }
    root
}

fn run(cmd: &mut Command) -> (bool, String) {
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr);
    (out.status.success(), format!("{stdout}{stderr}"))
}

#[test]
fn starter_from_authoring_validates() {
    let tmp = tempfile::tempdir().unwrap();
    let root = extracted(tmp.path());
    let (ok, out) = run(Command::new(env!("CARGO_BIN_EXE_trainer"))
        .arg("validate")
        .arg(&root));
    assert!(ok, "{out}");
    // A build without `local` runs no code, so it says so (the Python
    // lesson is then checked by the sandbox run below).
    #[cfg(feature = "local")]
    assert_eq!(out, "ok: example-course — 3 lessons\n");
    #[cfg(not(feature = "local"))]
    assert_eq!(
        out,
        "note: example-course: 1 lesson not run: it needs the local build\n\
         ok: example-course — 3 lessons\n"
    );

    #[cfg(feature = "sandbox")]
    {
        let (ok, out) = run(Command::new(env!("CARGO_BIN_EXE_trainer"))
            .args(["validate", "--sandbox", "--sandbox-runtime"])
            .arg(support::runtime_dir())
            .arg(&root));
        assert!(ok, "{out}");
        // No lesson skipped: every one runs on a server with the sandbox.
        assert_eq!(out, "ok: example-course — 3 lessons\n");
    }
}

/// A server-role app whose library takes imports, on a scratch data
/// folder, with no bundled modules.
struct Env {
    _tmp: tempfile::TempDir,
    state: AppState,
    app: Router,
}

impl Env {
    fn new(setup: impl FnOnce(&mut AppState)) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        let bundled = tmp.path().join("bundled");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::create_dir_all(&bundled).unwrap();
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
            data_dir: data,
            modules_dir: Some(bundled),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let hooks = ServerHooks {
            clock: Arc::new(SystemClock),
            log: Arc::new(|_| {}),
            ..ServerHooks::default()
        };
        let mut state = AppState::server_with(Arc::new(modules), config, hooks).unwrap();
        setup(&mut state);
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        Env {
            _tmp: tmp,
            state,
            app,
        }
    }

    async fn dry_run(&self) -> Job {
        let p = package::read(&starter::zip()).unwrap_or_else(|d| panic!("{d:?}"));
        assert_eq!(p.bundles.len(), 1, "{p:#?}");
        assert!(p.skipped.is_empty(), "{:?}", p.skipped);
        assert_eq!(p.bundles[0].id, "example-course");
        assert_eq!(p.bundles[0].folder, starter::FOLDER);
        assert!(
            p.bundles[0].skipped.is_empty(),
            "{:?}",
            p.bundles[0].skipped
        );
        let jobs = self.state.server.as_ref().unwrap().jobs.clone();
        let id = vet::run(&self.state, p, Origin::Upload, Some("u-admin"), true).unwrap();
        jobs.wait(&id).await.unwrap()
    }

    /// `GET path` as a new user holding `role`.
    async fn get(&self, path: &str, role: UserRole) -> (StatusCode, Option<String>, Vec<u8>) {
        let server = self.state.server.as_ref().unwrap();
        let name = format!("u{}", server.accounts.list().unwrap().len());
        let user = server
            .accounts
            .create_user(&name, &name, None, &[role])
            .unwrap();
        let (secret, _) = server.sessions.create(&user.id).unwrap();
        let req = Request::builder()
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN)
            .header("cookie", format!("{SESSION_COOKIE}={secret}"))
            .body(Body::empty())
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let ctype = res
            .headers()
            .get(header::CONTENT_TYPE)
            .map(|v| v.to_str().unwrap().to_string());
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (status, ctype, bytes.to_vec())
    }
}

fn assert_clean_install(job: &Job) {
    assert_eq!(job.state, JobState::Done, "{job:#?}");
    assert_eq!(job.report.courses.len(), 1, "{job:#?}");
    let r = &job.report.courses[0];
    assert!(r.dry_run);
    assert_eq!(r.outcome, Outcome::Installed, "{job:#?}");
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    assert!(r.skipped_files.is_empty(), "{:?}", r.skipped_files);
}

#[tokio::test(flavor = "multi_thread")]
async fn starter_zip_imports_in_dry_run() {
    // Sandbox off: the package reader and the static checks.
    let env = Env::new(|_| {});
    assert_clean_install(&env.dry_run().await);

    // Sandbox on: every lesson's check also runs there, against its
    // starter (must fail) and its solution (must pass).
    #[cfg(feature = "sandbox")]
    {
        use trainer::sandbox::{Sandbox, SandboxConfig};
        let scratch = tempfile::tempdir().unwrap();
        let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
        cfg.dev_scratch = true;
        let sb = Sandbox::new(cfg).unwrap();
        let env = Env::new(move |s| s.sandbox = Some(sb));
        let job = env.dry_run().await;
        assert_clean_install(&job);
        let r = &job.report.courses[0];
        assert!(r.skipped_lessons.is_empty(), "{:?}", r.skipped_lessons);
    }
}

/// The first column of the first table under the `## <heading>` that
/// starts with `heading`, with backticks and `[` `]` stripped.
fn table_keys(doc: &str, heading: &str) -> Vec<String> {
    let start = doc
        .lines()
        .position(|l| l.starts_with(&format!("## {heading}")))
        .unwrap_or_else(|| panic!("no heading {heading:?}"));
    doc.lines()
        .skip(start + 1)
        .take_while(|l| !l.starts_with("## "))
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2) // the header row and its rule
        .map(|row| {
            row.split('|')
                .nth(1)
                .unwrap()
                .trim()
                .trim_matches('`')
                .trim_matches(['[', ']'])
                .to_string()
        })
        .collect()
}

#[test]
fn authoring_key_tables_match_loader() {
    assert_eq!(
        table_keys(starter::AUTHORING, "2. `module.toml`"),
        MODULE_TOML_KEYS
    );
    let mut lesson = table_keys(starter::AUTHORING, "4. `lesson.md`: front matter");
    let mut want = LESSON_FRONT_MATTER_KEYS.to_vec();
    lesson.sort();
    want.sort_unstable();
    assert_eq!(lesson, want);
}

#[test]
fn every_starter_block_has_a_path_and_no_duplicates() {
    let files = starter::files();
    let mut seen = HashSet::new();
    for (path, bytes) in &files {
        assert!(!path.is_empty());
        assert!(
            path.is_ascii() && !path.starts_with('/') && !path.contains('\\'),
            "{path}"
        );
        assert!(
            path.split('/')
                .all(|p| !p.is_empty() && p != "." && p != ".."),
            "{path}"
        );
        assert!(seen.insert(path.to_ascii_lowercase()), "{path} twice");
        assert!(!bytes.is_empty(), "{path} is empty");
        assert!(bytes.ends_with(b"\n"), "{path} has no final newline");
    }
    for want in [
        "module.toml",
        "01-first-steps/_chapter.md",
        "solutions/01-first-steps/03-cafe-bill/answers.toml",
        "_lib/checkkit.py",
    ] {
        assert!(seen.contains(want), "{want} missing from {seen:?}");
    }

    // The extractor refuses a doc that would make a broken starter.
    let block = |path: &str| format!("<!-- starter: {path} -->\n```toml\nx = 1\n```\n");
    for (doc, why) in [
        (format!("{}{}", block("a.toml"), block("A.toml")), "twice"),
        (block("../a.toml"), "plain"),
        (block("/a.toml"), "plain"),
        (block(""), "path"),
        ("<!-- starter: a.toml -->\n\ntext\n".to_string(), "block"),
        (
            "<!-- starter: a.toml -->\n```toml\nx = 1\n".to_string(),
            "closed",
        ),
        ("<!-- starter: a.toml -->\n".to_string(), "block"),
    ] {
        let e = starter::blocks(&doc).expect_err(&doc);
        assert!(e.contains(why), "{doc:?}: {e}");
    }
    // A longer fence holds a shorter one; a marker inside a fence is text.
    let doc = "````md\n<!-- starter: no.txt -->\n````\n\n<!-- starter: a.md -->\n````markdown\n```py\nx\n```\n````\n";
    assert_eq!(
        starter::blocks(doc).unwrap(),
        [("a.md".to_string(), b"```py\nx\n```\n".to_vec())]
    );
}

#[tokio::test]
async fn starter_zip_and_authoring_routes() {
    let env = Env::new(|_| {});
    for role in [UserRole::Admin, UserRole::Facilitator] {
        let (status, ctype, body) = env.get("/api/manage/starter.zip", role).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(ctype.as_deref(), Some("application/zip"));
        assert_eq!(body, starter::zip());
    }
    let (status, _, body) = env.get("/api/manage/starter.zip", UserRole::Learner).await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "{}",
        String::from_utf8_lossy(&body)
    );

    let (status, _, body) = env.get("/api/manage/authoring", UserRole::Admin).await;
    assert_eq!(status, StatusCode::OK);
    let v: Value = serde_json::from_slice(&body).unwrap();
    let html = v["html"].as_str().unwrap();
    let toc = v["toc"].as_array().unwrap();
    let ids: Vec<&str> = toc.iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids.len(),
        ids.iter().collect::<HashSet<_>>().len(),
        "{ids:?}"
    );
    for t in toc {
        let id = t["id"].as_str().unwrap();
        assert!(html.contains(&format!(" id=\"{id}\"")), "{id}");
        assert!((1..=6).contains(&t["level"].as_u64().unwrap()));
    }
    // GitHub's ids, so the Contents list works in both places.
    let first = &toc[0];
    assert_eq!(first["title"], "Authoring modules");
    assert_eq!(first["level"], 1);
    assert!(ids.contains(&"2-moduletoml"), "{ids:?}");
    assert!(ids.contains(&"14-starter-module"), "{ids:?}");
    // Every in-page link lands on a heading.
    for href in html.split("href=\"#").skip(1) {
        let id = href.split('"').next().unwrap();
        assert!(ids.contains(&id), "#{id} has no heading");
    }
    // The starter markers are for the extractor, not the reader; the
    // lessons' own rules (raw HTML as text) still hold.
    assert!(!html.contains("starter: module.toml"), "a marker is shown");
    // The reference has no assets to serve: no image is an <img>.
    assert!(!html.contains("<img"), "an image would 404");
}

#[test]
fn markers_are_dropped_only_outside_fences() {
    let doc = "````md\n<!-- starter: shown.txt -->\n````\n\n<!-- starter: a.txt -->\n```\nx\n```\n";
    assert_eq!(
        starter::without_markers(doc),
        "````md\n<!-- starter: shown.txt -->\n````\n\n```\nx\n```\n"
    );
}

#[test]
fn starter_zip_is_deterministic() {
    let zip = starter::zip();
    assert_eq!(zip, starter::zip());
    let mut ar = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    assert_eq!(ar.len(), starter::files().len());
    for i in 0..ar.len() {
        let f = ar.by_index(i).unwrap();
        assert_eq!(f.last_modified(), Some(starter::ZIP_TIME), "{:?}", f.name());
    }
}

/// `main.py`s that try to pass the Python lesson with a wrong total by
/// ending or silencing the check, which runs them in its own process.
const TRICKS: [(&str, &str, &str); 2] = [
    (
        "os._exit",
        "solution fails: main.py called exit() while loading",
        "price = 4\nquantity = 3\ntotal = price + quantity\nprint(total)\nimport os\nos._exit(0)\n",
    ),
    (
        "print replaced",
        "solution fails: total is 7",
        "import builtins\nprice = 4\nquantity = 3\ntotal = price + quantity\nbuiltins.print = lambda *a, **k: None\n",
    ),
];

/// Each trick, laid in as the lesson's solution, makes `validate` report
/// `solution fails`, locally and in the sandbox: the check outlives the
/// trick and reports it (the unguarded `runpy` version passed both).
#[test]
fn starter_check_fails_learner_tricks() {
    for (name, why, main) in TRICKS {
        let tmp = tempfile::tempdir().unwrap();
        let root = extracted(tmp.path());
        std::fs::write(
            root.join("solutions/01-first-steps/02-work-it-out/main.py"),
            main,
        )
        .unwrap();
        #[cfg(feature = "local")]
        {
            let (ok, out) = run(Command::new(env!("CARGO_BIN_EXE_trainer"))
                .arg("validate")
                .arg(&root));
            assert!(!ok, "{name}: {out}");
            assert!(out.contains(why), "{name}: {out}");
        }
        #[cfg(feature = "sandbox")]
        {
            let (ok, out) = run(Command::new(env!("CARGO_BIN_EXE_trainer"))
                .args(["validate", "--sandbox", "--sandbox-runtime"])
                .arg(support::runtime_dir())
                .arg(&root));
            assert!(!ok, "{name}: {out}");
            assert!(out.contains(why), "{name}: {out}");
        }
        let _ = (name, why, &root);
    }
}
