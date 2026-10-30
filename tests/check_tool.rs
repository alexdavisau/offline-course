//! The `tool` check (Plan 10 Task 7, design section 3.4): the version read
//! from pasted output, and the local app's direct run of the command.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::check::tool::check_tool_output;
use trainer::check::CheckSpec;
use trainer::module::load_modules;
use trainer::web::{app, AppState, SharedModules};

fn spec(name: &str, version: &str, min: &str) -> CheckSpec {
    toml::from_str(&format!(
        "type = \"tool\"\nname = {name:?}\ncommand = [\"nvim\", \"--version\"]\nversion = {version:?}\nmin_version = {min:?}\n"
    ))
    .unwrap()
}

fn nvim() -> CheckSpec {
    spec("Neovim", r"NVIM v(\d+\.\d+\.\d+)", "0.10")
}

#[test]
fn tool_reads_version_from_pasted_output() {
    let o = check_tool_output(&nvim(), "NVIM v0.11.2\r\nBuild type: Release");
    assert!(o.passed, "{:?}", o.failures);
    assert!(o.failures.is_empty());
}

#[test]
fn tool_too_old() {
    let o = check_tool_output(&nvim(), "NVIM v0.9.5\nBuild type: Release\n");
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec!["found Neovim 0.9.5; this course needs 0.10 or later".to_string()]
    );
}

#[test]
fn tool_no_version() {
    let o = check_tool_output(&nvim(), "command not found");
    assert!(!o.passed);
    assert_eq!(
        o.failures,
        vec![
            "no version found in that output: run nvim --version and paste everything it prints"
                .to_string()
        ]
    );
}

/// The no-version message names what the learner types on their OS (the
/// lesson's `display` for it), and only pasted mode asks for a paste
/// (final review M1).
#[test]
fn tool_no_version_names_the_command_for_the_os_and_the_mode() {
    use trainer::check::tool::{check_tool_output_as, ToolMode};
    let s: CheckSpec = toml::from_str(
        "type = \"tool\"\nname = \"Python\"\ncommand = [\"python3\", \"--version\"]\nversion = 'Python (\\d+\\.\\d+)'\nmin_version = \"3.10\"\ndisplay = { windows = \"py --version\" }\n",
    )
    .unwrap();
    let msg = |os, mode| check_tool_output_as(&s, "nothing", os, mode).failures;
    assert_eq!(
        msg(Some("windows"), ToolMode::Pasted),
        ["no version found in that output: run py --version and paste everything it prints"]
    );
    // No display for this OS, or no OS known: `command` as written.
    for os in [Some("macos"), None] {
        assert_eq!(
            msg(os, ToolMode::Pasted),
            ["no version found in that output: run python3 --version and paste everything it prints"]
        );
    }
    // A direct run shows no paste box: it says where to look instead.
    assert_eq!(
        msg(Some("windows"), ToolMode::Direct),
        ["no version found in what py --version printed: run it in a terminal to see what it prints"]
    );
}

#[test]
fn tool_two_versions_uses_first() {
    // The first match decides, even when a later one would pass.
    let o = check_tool_output(&nvim(), "NVIM v0.9.5\nLuaJIT 2.1\nNVIM v0.11.0\n");
    assert_eq!(
        o.failures,
        vec!["found Neovim 0.9.5; this course needs 0.10 or later".to_string()]
    );
    let o = check_tool_output(&nvim(), "NVIM v0.11.0\nNVIM v0.9.5\n");
    assert!(o.passed, "{:?}", o.failures);
}

#[test]
fn tool_compares_components_as_numbers() {
    // 0.10 is later than 0.9, and missing parts count as 0.
    let s = spec("Neovim", r"v(\d+(?:\.\d+)*)", "0.10.0");
    assert!(check_tool_output(&s, "v0.10").passed);
    assert!(!check_tool_output(&s, "v0.9.99").passed);
    assert!(check_tool_output(&s, "v1").passed);
}

#[test]
fn tool_check_reads_the_answer_through_run_check() {
    // A tool lesson's Check reads the pasted text as its answer.
    let dir = tempfile::tempdir().unwrap();
    let exec = trainer::check::exec::NoExec;
    let ctx = trainer::check::CheckContext {
        module_dir: dir.path(),
        lesson_dir: dir.path(),
        work_dir: dir.path(),
        answer: Some("NVIM v0.11.2"),
        answers: None,
        nvim_lesson: false,
        exec: &exec,
    };
    assert!(trainer::check::run_check(&nvim(), &ctx).passed);
}

// ---- the lesson API and the direct run ----

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";
const BODY: &str =
    "# Get set up\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nT.\n\n## Check\n\nChecked.\n";

/// Module `setup`: a tool lesson whose command prints `out`, and a later
/// lesson that names it as its setup lesson.
fn module(root: &Path, command: &str) {
    let m = root.join("setup");
    let ch = m.join("01-ch");
    std::fs::create_dir_all(ch.join("01-get-set-up")).unwrap();
    std::fs::create_dir_all(ch.join("02-next")).unwrap();
    std::fs::write(
        m.join("module.toml"),
        "id = \"setup\"\nversion = \"0.1.0\"\ntitle = \"Setup\"\nkind = \"tech\"\n",
    )
    .unwrap();
    std::fs::write(ch.join("_chapter.md"), "# Ch\n").unwrap();
    std::fs::write(
        ch.join("01-get-set-up/lesson.md"),
        format!(
            "+++\nkey = \"get-set-up\"\nwork_area = \"answer\"\n\n[check]\ntype = \"tool\"\nname = \"Neovim\"\ncommand = {command}\nversion = 'NVIM v(\\d+\\.\\d+\\.\\d+)'\nmin_version = \"0.10\"\n+++\n{BODY}"
        ),
    )
    .unwrap();
    std::fs::write(
        ch.join("02-next/lesson.md"),
        format!(
            "+++\nkey = \"next\"\nwork_area = \"answer\"\nproject = true\nneeds_setup = \"get-set-up\"\n\n[check]\ntype = \"answer\"\nexpected = \"x\"\n+++\n{BODY}"
        ),
    )
    .unwrap();
}

struct Local {
    app: Router,
    state: AppState,
    _dirs: (tempfile::TempDir, tempfile::TempDir),
}

fn local(command: &str) -> Local {
    let modules = tempfile::tempdir().unwrap();
    module(modules.path(), command);
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(modules.path());
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let state = AppState::local(shared, data.path(), 4747, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    Local {
        app: app(state.clone()),
        state,
        _dirs: (modules, data),
    }
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn get(path: &str) -> Request<Body> {
    Request::get(path)
        .header("host", HOST)
        .body(Body::empty())
        .unwrap()
}

fn post(path: &str, body: Value) -> Request<Body> {
    Request::post(path)
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

/// A TOML array running the test helper (src/bin/trainer-test-helper.rs)
/// with `steps`, for a lesson's `command`: portable, so the direct-run tests
/// run on Windows too.
#[cfg(feature = "local")]
fn helper_command(steps: &[&str]) -> String {
    let all: Vec<String> = std::iter::once(env!("CARGO_BIN_EXE_trainer-test-helper"))
        .chain(steps.iter().copied())
        // TOML literal strings: a Windows path's backslashes stay as written.
        .map(|a| format!("'{a}'"))
        .collect();
    format!("[{}]", all.join(", "))
}

/// A tool's `display` (what the learner types on one OS family) reaches the
/// page as written; the check still runs `command`.
#[tokio::test]
async fn lesson_api_sends_the_tool_display() {
    let f = local("[\"nvim\", \"--version\"]\ndisplay = { windows = \"nvim.exe --version\" }");
    let (status, v) = send(&f.app, get("/api/lessons/setup/get-set-up")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["tool"]["display"],
        json!({"windows": "nvim.exe --version"})
    );
    assert_eq!(v["tool"]["command"], json!(["nvim", "--version"]));
}

#[tokio::test]
async fn lesson_api_describes_the_tool_and_the_setup_lesson() {
    let f = local(r#"["nvim", "--version"]"#);
    let (status, v) = send(&f.app, get("/api/lessons/setup/get-set-up")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["tool"],
        json!({
            "command": ["nvim", "--version"],
            "display": {},
            "direct_ok": cfg!(feature = "local"),
            "app_os": trainer::platform::os_family(),
        })
    );
    assert!(["windows", "macos", "linux"].contains(&trainer::platform::os_family()));
    // A lesson without a tool check has none.
    let (_, v) = send(&f.app, get("/api/lessons/setup/next")).await;
    assert_eq!(v["tool"], Value::Null, "{v}");
    // Its setup lesson, not passed yet.
    assert_eq!(
        v["needs_setup"],
        json!({"key": "get-set-up", "title": "Get set up", "done": false})
    );
    // Pasted output passes the setup lesson; the notice then says done.
    let (_, out) = send(
        &f.app,
        post(
            "/api/lessons/setup/get-set-up/check",
            json!({"answer": "NVIM v0.11.2\nBuild type: Release"}),
        ),
    )
    .await;
    assert_eq!(out["passed"], true, "{out}");
    let (_, v) = send(&f.app, get("/api/lessons/setup/next")).await;
    assert_eq!(v["needs_setup"]["done"], true, "{v}");
}

#[tokio::test]
async fn os_blocks_render_as_marked_divs() {
    let f = local(r#"["nvim", "--version"]"#);
    let lesson = f.state.modules.snapshot().modules[0]
        .root
        .join("01-ch/01-get-set-up/lesson.md");
    let text = std::fs::read_to_string(&lesson).unwrap();
    let blocks = "Install it.\n\n<!-- os: windows -->\nRun `winget install Neovim.Neovim`.\n<!-- /os -->\n\n<!-- os: macos -->\nRun `brew install neovim`.\n<!-- /os -->\n\n<!-- os: linux-other -->\nSee your distribution's docs.\n<!-- /os -->\n\nThen check.\n\n## Concept";
    std::fs::write(&lesson, text.replacen("## Concept", blocks, 1)).unwrap();
    let (loaded, errors) = load_modules(lesson.ancestors().nth(4).unwrap());
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let data = tempfile::tempdir().unwrap();
    let state = AppState::local(shared, data.path(), 4747, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    let (status, v) = send(&app(state), get("/api/lessons/setup/get-set-up")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let html = v["html"].as_str().unwrap();
    assert!(
        html.contains("<div data-os=\"windows\">\n<p>Run <code>winget install Neovim.Neovim</code>.</p>\n</div>"),
        "{html}"
    );
    assert!(html.contains("<div data-os=\"macos\">"), "{html}");
    assert!(html.contains("<div data-os=\"linux-other\">"), "{html}");
    assert!(html.contains("<p>Install it.</p>"), "{html}");
    assert!(html.contains("<p>Then check.</p>"), "{html}");
    assert!(!html.contains("os:"), "{html}");
    assert!(!html.contains("/os"), "{html}");
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_checks_the_command_output() {
    let f = local(&helper_command(&[
        "out",
        "NVIM v0.11.2",
        "err",
        "Build type: Release",
    ]));
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let output = v["output"].as_str().unwrap();
    assert!(output.contains("NVIM v0.11.2"), "{output}");
    assert!(output.contains("Build type: Release"), "{output}");
    // Recorded like any Check: the lesson is done.
    let learner = f.state.store.learners().unwrap().remove(0);
    let events = f.state.store.events_for(&learner.id).unwrap();
    assert!(
        events
            .iter()
            .any(|e| e.lesson_id == "setup/get-set-up"
                && e.kind == trainer::progress::EventKind::Passed),
        "{events:?}"
    );
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_too_old_fails_with_the_version() {
    let f = local(&helper_command(&["out", "NVIM v0.9.5"]));
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(
        v["failures"],
        json!(["found Neovim 0.9.5; this course needs 0.10 or later"])
    );
}

/// What a direct run's failure names: the lesson's `display` for the app's
/// OS family, and never a paste box the page doesn't show (final review M1).
#[cfg(feature = "local")]
const DISPLAY: &str =
    "\ndisplay = { windows = \"win-cmd --version\", macos = \"mac-cmd --version\", linux = \"linux-cmd --version\" }";

#[cfg(feature = "local")]
fn shown_here() -> String {
    format!(
        "{}-cmd --version",
        trainer::platform::os_family()
            .replace("windows", "win")
            .replace("macos", "mac")
    )
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_without_a_version_names_the_command_for_this_os() {
    let f = local(&format!(
        "{}{DISPLAY}",
        helper_command(&["out", "no version here"])
    ));
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["failures"],
        json!([format!(
            "no version found in what {} printed: run it in a terminal to see what it prints",
            shown_here()
        )])
    );
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_of_a_missing_program_says_so() {
    let f = local(r#"["trainer-no-such-program-7", "--version"]"#);
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false, "{v}");
    let first = v["failures"][0].as_str().unwrap();
    assert!(first.contains("trainer-no-such-program-7"), "{first}");
    assert!(first.contains("installed"), "{first}");
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_kills_a_hung_program_after_ten_seconds() {
    let pids = tempfile::tempdir().unwrap();
    let pid_file = pids.path().join("pid");
    let f = local(&format!(
        "{}{DISPLAY}",
        helper_command(&["pidfile", pid_file.to_str().unwrap(), "sleep", "60000"])
    ));
    let started = std::time::Instant::now();
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    let took = started.elapsed();
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false, "{v}");
    assert_eq!(
        v["failures"],
        json!([format!(
            "{} didn't finish within 10 s: run it in a terminal to see what it prints",
            shown_here()
        )])
    );
    assert!(took < std::time::Duration::from_secs(15), "{took:?}");
    let pid: u32 = std::fs::read_to_string(&pid_file)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(
        !trainer::platform::process::is_alive(pid),
        "pid {pid} leaked"
    );
}

#[cfg(feature = "local")]
#[tokio::test]
async fn direct_run_output_is_capped_at_64_kib() {
    // The version first, then 100,000 more bytes: checked, saved and
    // answered at most 64 KiB, saying it was cut.
    let f = local(&helper_command(&[
        "out",
        "NVIM v0.11.2",
        "bytes",
        "100000",
        "x",
    ]));
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    let output = v["output"].as_str().unwrap();
    assert!(output.starts_with("NVIM v0.11.2\n"), "{}", &output[..40]);
    assert!(
        output.ends_with(trainer::check::tool::OUTPUT_CUT_NOTE),
        "{}",
        &output[output.len() - 80..]
    );
    assert!(
        output.len()
            <= trainer::check::tool::TOOL_OUTPUT_CAP + trainer::check::tool::OUTPUT_CUT_NOTE.len(),
        "{}",
        output.len()
    );
    let (_, saved) = send(
        &f.app,
        get("/api/lessons/setup/get-set-up/files/answer.txt"),
    )
    .await;
    assert_eq!(
        saved["content"].as_str(),
        Some(output),
        "the saved answer is the capped output"
    );
    // Short output is kept whole, with no note.
    let f = local(&helper_command(&["out", "NVIM v0.11.2"]));
    let (_, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(v["output"], "NVIM v0.11.2\n", "{v}");
}

#[cfg(feature = "local")]
#[tokio::test]
#[cfg(unix)]
async fn direct_run_with_lost_output_is_not_checked() {
    // A job that left the process group holds the pipe past the 10 s
    // deadline: the output can't be read in full, so nothing is checked
    // or recorded, even though the version was printed. Unix only: it
    // leaves with setsid(2), and a Windows child can't leave its Job Object.
    // Python's os.setsid, as in tests/check_command.rs: macOS has no
    // setsid(1) command. The shell waits until the job has left, so ending
    // the group can't catch it first.
    let left = tempfile::tempdir().unwrap();
    let marker = left.path().join("left");
    let m = marker.to_str().unwrap();
    let script = format!(
        "echo 'NVIM v0.11.2'; \
         python3 -c 'import os,sys,time; os.setsid(); open(sys.argv[1],\"w\").close(); time.sleep(12)' '{m}' & \
         while [ ! -e '{m}' ]; do sleep 0.02; done"
    );
    let f = local(&serde_json::to_string(&["sh", "-c", &script]).unwrap());
    let (status, v) = send(
        &f.app,
        post("/api/lessons/setup/get-set-up/tool", json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], false, "{v}");
    assert!(
        v["failures"][0]
            .as_str()
            .unwrap()
            .contains("couldn't be read in full"),
        "{v}"
    );
    let learner = f.state.store.learners().unwrap().remove(0);
    assert!(
        f.state.store.events_for(&learner.id).unwrap().is_empty(),
        "not recorded"
    );
}

#[tokio::test]
async fn direct_run_is_404_for_a_lesson_without_a_tool() {
    let f = local(r#"["nvim", "--version"]"#);
    let (status, _) = send(&f.app, post("/api/lessons/setup/next/tool", json!({}))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

// ---- the server: pasted only ----

const SRV_HOST: &str = "192.168.1.22:8747";
const SRV_ORIGIN: &str = "http://192.168.1.22:8747";

#[tokio::test]
async fn server_has_no_direct_run() {
    use axum::http::{header, HeaderValue};
    use trainer::accounts::UserRole;
    use trainer::server::{CookieSecure, ServerConfig};

    let modules = tempfile::tempdir().unwrap();
    // Never run: the server has no direct run.
    module(
        modules.path(),
        "[\"nvim\", \"--version\"]\ndisplay = { windows = \"nvim.exe --version\" }",
    );
    let data = tempfile::tempdir().unwrap();
    let (loaded, errors) = load_modules(modules.path());
    assert!(errors.is_empty(), "{errors:?}");
    let shared = Arc::new(SharedModules::new(loaded, errors));
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![SRV_ORIGIN.parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.path().to_path_buf(),
        modules_dir: Some(modules.path().to_path_buf()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let state = AppState::server(shared, config).unwrap();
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
    let req = |method: &str, path: &str, body: Option<Value>| {
        let b = Request::builder()
            .method(method)
            .uri(path)
            .header("host", SRV_HOST)
            .header("origin", SRV_ORIGIN)
            .header("content-type", "application/json");
        b.body(body.map_or(Body::empty(), |v| Body::from(v.to_string())))
            .unwrap()
    };

    let (status, v) = send(&app, req("GET", "/api/lessons/setup/get-set-up", None)).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["runs_here"], true, "{v}");
    assert_eq!(v["tool"]["direct_ok"], false, "{v}");
    assert_eq!(v["tool"]["app_os"], Value::Null, "{v}");
    let (status, _) = send(
        &app,
        req(
            "POST",
            "/api/lessons/setup/get-set-up/tool",
            Some(json!({})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Pasted output is checked on the server.
    let (status, v) = send(
        &app,
        req(
            "POST",
            "/api/lessons/setup/get-set-up/check",
            Some(json!({"answer": "NVIM v0.11.2"})),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["passed"], true, "{v}");
    // No version: the message names what the page told the learner to run
    // on their practice OS, when the page says which (final review M1).
    let no_version = |os: Option<&str>| {
        let mut body = json!({"answer": "command not found"});
        if let Some(os) = os {
            body["os"] = json!(os);
        }
        req("POST", "/api/lessons/setup/get-set-up/check", Some(body))
    };
    let (status, v) = send(&app, no_version(Some("windows"))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        v["failures"],
        json!(["no version found in that output: run nvim.exe --version and paste everything it prints"])
    );
    for os in [None, Some("linux"), Some("plan9")] {
        let (_, v) = send(&app, no_version(os)).await;
        assert_eq!(
            v["failures"],
            json!(["no version found in that output: run nvim --version and paste everything it prints"]),
            "{os:?}"
        );
    }
}
