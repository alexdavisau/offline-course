//! `/healthz` and the sandbox (Plan 2c Q7): `"sandbox": "off"` without
//! one; with one, 200 `"ok"` only while its last self-test passed, else 503
//! with only "sandbox: self-test failed" or "… stale" as the reason. And `serve` refuses to start on a sandbox
//! it can't build.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

fn state(data: &Path) -> AppState {
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: data.to_path_buf(),
        modules_dir: Some(data.to_path_buf()),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    AppState::server(Arc::new(SharedModules::new(vec![], vec![])), config).unwrap()
}

/// The in-container probe: loopback Host, no session.
async fn healthz(app: &Router) -> (StatusCode, Value) {
    let req = Request::get("/healthz")
        .header("host", "127.0.0.1:8747")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn healthz_sandbox_off_without_one() {
    let data = tempfile::tempdir().unwrap();
    let (status, v) = healthz(&app(state(data.path()))).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["sandbox"], "off", "{v}");
    // A library loaded before the app is built is ready at once.
    assert_eq!(v["courses"], "ready", "{v}");
}

/// `serve` with a runtime it can't load exits non-zero with the reason, and
/// never says it is listening.
#[test]
fn serve_refuses_a_sandbox_it_cannot_build() {
    let data = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path())
        .arg("--modules")
        .arg(data.path())
        .args([
            "--sandbox-runtime",
            "/nonexistent-runtime",
            "--sandbox-scratch",
        ])
        .arg(scratch.path())
        .arg("--sandbox-dev-scratch")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stdout}{stderr}");
    assert!(!stdout.contains("listening"), "{stdout}");
    if cfg!(feature = "sandbox") {
        assert!(
            // Joined with the OS's separator: `\` on Windows.
            stderr.contains(&format!(
                "/nonexistent-runtime{}python.wasm",
                std::path::MAIN_SEPARATOR
            )),
            "{stderr}"
        );
    } else {
        assert!(stderr.contains("this build has no sandbox"), "{stderr}");
    }
    // The scratch folder alone is refused by the flags themselves.
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--sandbox-scratch"])
        .arg(scratch.path())
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--sandbox-runtime"));
}

#[cfg(feature = "sandbox")]
#[path = "support/runtime.rs"]
mod support;

/// ok with a working sandbox; 503 `sandbox: self-test failed` (and no
/// more) once its runtime can't be read and the self-test runs again; ok
/// again once it can.
#[cfg(all(feature = "sandbox", unix))]
#[tokio::test(flavor = "multi_thread")]
async fn healthz_reports_sandbox() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    use trainer::sandbox::{Sandbox, SandboxConfig};
    support::require_sqlite("healthz_reports_sandbox");
    // Root reads through mode 000, so the unreadable half can't be shown.
    // SAFETY: geteuid has no preconditions and can't fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: running as root, which can read an unreadable folder");
        return;
    }
    // A runtime of our own whose `lib` can be taken away: links to ours.
    let real = support::runtime_dir();
    let rt = tempfile::tempdir().unwrap();
    symlink(real.join("python.wasm"), rt.path().join("python.wasm")).unwrap();
    symlink(real.join("lib"), rt.path().join("lib")).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = SandboxConfig::new(rt.path(), scratch.path());
    cfg.dev_scratch = true;
    cfg.slots = 1;
    let sandbox = Sandbox::new(cfg).unwrap();

    let data = tempfile::tempdir().unwrap();
    let mut st = state(data.path());
    st.sandbox = Some(sandbox.clone());
    let app = app(st);
    // Before any self-test: not healthy yet.
    let (status, v) = healthz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["reason"], "sandbox: self-test failed", "{v}");
    // The marker, so a second `trainer local` on this port knows it's us.
    assert_eq!(v["app"], "trainer", "{v}");

    sandbox.refresh_health().await.unwrap();
    let (status, v) = healthz(&app).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(
        (v["ok"].as_bool(), v["sandbox"].as_str()),
        (Some(true), Some("ok")),
        "{v}"
    );

    // The standard library becomes unreadable.
    let lib = rt.path().join("lib");
    std::fs::remove_file(&lib).unwrap();
    std::fs::create_dir(&lib).unwrap();
    std::fs::set_permissions(&lib, std::fs::Permissions::from_mode(0o000)).unwrap();
    let forced = sandbox.refresh_health().await;
    let (status, v) = healthz(&app).await;
    std::fs::set_permissions(&lib, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(
        forced.is_err(),
        "the self-test passed without a standard library"
    );
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["ok"], false, "{v}");
    // The route is public: the reason names no path and no output, only
    // that the self-test failed (the detail is the server log's).
    assert_eq!(v["reason"], "sandbox: self-test failed", "{v}");
    let detail = forced.unwrap_err();
    assert!(
        detail.starts_with("sandbox: ") && detail.len() > 30,
        "{detail}"
    );
    assert!(v.get("sandbox").is_none(), "{v}");

    // Back again.
    std::fs::remove_dir(&lib).unwrap();
    symlink(real.join("lib"), &lib).unwrap();
    sandbox.refresh_health().await.unwrap();
    let (status, v) = healthz(&app).await;
    assert_eq!(
        (status, v["sandbox"].as_str()),
        (StatusCode::OK, Some("ok")),
        "{v}"
    );
}

/// A pass doesn't count for ever: once the last one is older than
/// `self_test_max_age` (a watcher that died, a self-test that hangs),
/// `/healthz` is 503 `sandbox: self-test stale`, until the next pass.
#[cfg(feature = "sandbox")]
#[tokio::test(flavor = "multi_thread")]
async fn healthz_refuses_a_stale_self_test() {
    use std::time::Duration;
    use trainer::sandbox::{Sandbox, SandboxConfig, SELF_TEST_EVERY, SELF_TEST_MAX_AGE};
    support::require_sqlite("healthz_refuses_a_stale_self_test");
    assert!(
        SELF_TEST_MAX_AGE >= 2 * SELF_TEST_EVERY,
        "the default allows a missed round"
    );
    let scratch = tempfile::tempdir().unwrap();
    let mut cfg = SandboxConfig::new(support::runtime_dir(), scratch.path());
    assert_eq!(cfg.self_test_max_age, SELF_TEST_MAX_AGE);
    cfg.dev_scratch = true;
    cfg.slots = 1;
    cfg.self_test_max_age = Duration::from_millis(300);
    let sandbox = Sandbox::new(cfg).unwrap();
    let data = tempfile::tempdir().unwrap();
    let mut st = state(data.path());
    st.sandbox = Some(sandbox.clone());
    let app = app(st);

    sandbox.refresh_health().await.unwrap();
    let (status, v) = healthz(&app).await;
    assert_eq!(
        (status, v["sandbox"].as_str()),
        (StatusCode::OK, Some("ok")),
        "{v}"
    );
    tokio::time::sleep(Duration::from_millis(500)).await;
    let (status, v) = healthz(&app).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{v}");
    assert_eq!(v["reason"], "sandbox: self-test stale", "{v}");
    // The age is the server log's, not the public route's.
    let detail = sandbox.health().unwrap_err();
    assert!(
        detail.starts_with("sandbox: self-test stale: the last pass was"),
        "{detail}"
    );
    sandbox.refresh_health().await.unwrap();
    let (status, _) = healthz(&app).await;
    assert_eq!(status, StatusCode::OK);
}

/// `serve` starts only on the runtime this build records: our runtime
/// passes the check, and one whose standard library differs is refused
/// before anything listens.
#[cfg(all(feature = "sandbox", unix))]
#[test]
fn serve_refuses_a_runtime_that_is_not_ours() {
    use std::os::unix::fs::symlink;
    support::require_sqlite("serve_refuses_a_runtime_that_is_not_ours");
    let real = support::runtime_dir();
    trainer::sandbox::verify_runtime(&real).expect("our runtime is the recorded one");

    // Our python.wasm, but a standard library of one file.
    let rt = tempfile::tempdir().unwrap();
    symlink(real.join("python.wasm"), rt.path().join("python.wasm")).unwrap();
    std::fs::create_dir_all(rt.path().join("lib/python3.15")).unwrap();
    std::fs::write(rt.path().join("lib/python3.15/os.py"), "").unwrap();
    let data = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path())
        .arg("--modules")
        .arg(data.path())
        .arg("--sandbox-runtime")
        .arg(rt.path())
        .arg("--sandbox-scratch")
        .arg(scratch.path())
        .arg("--sandbox-dev-scratch")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stdout}{stderr}");
    assert!(!stdout.contains("listening"), "{stdout}");
    assert!(
        stderr.contains("standard library is not the one this build records"),
        "{stderr}"
    );
}

/// A capacity variable that isn't a number stops `serve` with the reason.
#[test]
fn serve_refuses_a_bad_capacity_setting() {
    let data = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path())
        .args(["--sandbox-runtime", "/rt", "--sandbox-scratch", "/sandbox"])
        .env("TRAINER_SANDBOX_SLOTS", "eight")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("TRAINER_SANDBOX_SLOTS is \"eight\", not a whole number"),
        "{stderr}"
    );
}
