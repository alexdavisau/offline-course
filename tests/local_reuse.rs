//! The packaged app's lifecycle (final review I2). A second `trainer local`
//! on a busy port: when the program there is this app, it says so (and
//! opens the browser on it with `--open`) and exits 0; anything else is
//! still the bind error. `POST /api/local/quit` stops the app, behind the
//! same Host/Origin guard as every other local change.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};

fn modules() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/mini"))
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn local(port: u16, data: &Path, extra: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_trainer"));
    c.arg("local")
        .arg("--port")
        .arg(port.to_string())
        .arg("--modules")
        .arg(modules())
        .arg("--data-dir")
        .arg(data)
        .args(extra)
        .stdin(Stdio::null());
    c
}

/// Kills the first app however the test ends.
struct Running(Child);

impl Running {
    /// Its exit status, if it exits within `secs`.
    fn exits_within(&mut self, secs: u64) -> Option<std::process::ExitStatus> {
        for _ in 0..secs * 10 {
            if let Some(status) = self.0.try_wait().unwrap() {
                return Some(status);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        None
    }
}

/// One request to the app as a browser on its page would send it, with
/// `origin` if given: the status and the body.
fn http(port: u16, method: &str, path: &str, origin: Option<&str>) -> (u16, String) {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    let origin = origin
        .map(|o| format!("origin: {o}\r\n"))
        .unwrap_or_default();
    write!(
        s,
        "{method} {path} HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\n{origin}content-length: 0\r\nconnection: close\r\n\r\n"
    )
    .unwrap();
    let mut res = String::new();
    s.read_to_string(&mut res).unwrap();
    let status = res
        .split(' ')
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let body = res
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    (status, body)
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The first app on `port`, once it says it is listening.
fn start(port: u16, data: &Path) -> Running {
    let mut child = local(port, data, &[])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let running = Running(child);
    let mut line = String::new();
    loop {
        line.clear();
        assert!(out.read_line(&mut line).unwrap() > 0, "the app exited");
        if line.starts_with("Training is running at") {
            break;
        }
    }
    // Keep reading so the app never blocks on a full pipe.
    std::thread::spawn(move || {
        let _ = std::io::copy(&mut out, &mut std::io::sink());
    });
    running
}

fn text(out: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_second_launch_finds_the_running_app_and_exits_0() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let port = free_port();
    let _first = start(port, a.path());
    let out = local(port, b.path(), &[]).output().unwrap();
    let (stdout, stderr) = text(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(
        stdout.contains(&format!("already running at http://127.0.0.1:{port}/")),
        "{stdout}"
    );
}

#[test]
fn a_busy_port_held_by_something_else_is_still_an_error() {
    let data = tempfile::tempdir().unwrap();
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = other.local_addr().unwrap().port();
    // Answers every request as some other web server would.
    std::thread::spawn(move || {
        for mut s in other.incoming().flatten() {
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let _ = s.write_all(
                b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 11\r\nconnection: close\r\n\r\n{\"ok\":true}",
            );
        }
    });
    let out = local(port, data.path(), &[]).output().unwrap();
    let (stdout, stderr) = text(&out);
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains(&format!("cannot bind 127.0.0.1:{port}")),
        "{stderr}"
    );
    assert!(!stdout.contains("already running"), "{stdout}");
}

/// This app on the port, unhealthy (its `/healthz` answers 503, such as a
/// data folder it can no longer write): a second launch says so, instead of
/// blaming another program.
#[test]
fn a_busy_port_held_by_an_unhealthy_copy_of_this_app_says_so() {
    let data = tempfile::tempdir().unwrap();
    let other = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = other.local_addr().unwrap().port();
    // Answers as this app does when a health probe fails.
    std::thread::spawn(move || {
        let body = br#"{"ok":false,"app":"trainer","reason":"data directory not writable"}"#;
        for mut s in other.incoming().flatten() {
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let head = format!(
                "HTTP/1.1 503 Service Unavailable\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(body);
        }
    });
    let out = local(port, data.path(), &[]).output().unwrap();
    let (stdout, stderr) = text(&out);
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains("Training is already running on this port but isn't healthy")
            && stderr.contains("data directory not writable"),
        "{stderr}"
    );
    assert!(!stderr.contains("another program"), "{stderr}");
}

/// With `--open` the browser is opened on the running app: a stand-in
/// `xdg-open` on PATH records what it was given.
#[cfg(target_os = "linux")]
#[test]
fn a_second_launch_with_open_opens_the_browser_on_it() {
    use std::os::unix::fs::PermissionsExt;
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let bin = tempfile::tempdir().unwrap();
    let record = bin.path().join("opened");
    let fake = bin.path().join("xdg-open");
    std::fs::write(
        &fake,
        format!("#!/bin/sh\nprintf '%s' \"$1\" > '{}'\n", record.display()),
    )
    .unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let port = free_port();
    let _first = start(port, a.path());
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = local(port, b.path(), &["--open"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", text(&out));
    // The launcher runs detached: give it a moment.
    let want = format!("http://127.0.0.1:{port}/");
    for _ in 0..50 {
        if std::fs::read_to_string(&record).is_ok_and(|s| s == want) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("the browser was not opened on {want}");
}

#[test]
fn quit_stops_the_app_and_only_from_its_own_page() {
    let data = tempfile::tempdir().unwrap();
    let port = free_port();
    let mut app = start(port, data.path());
    let own = format!("http://127.0.0.1:{port}");
    // A page elsewhere, or a request with no Origin, can't stop it.
    assert_eq!(http(port, "POST", "/api/local/quit", None).0, 403);
    assert_eq!(
        http(port, "POST", "/api/local/quit", Some("http://evil.example")).0,
        403
    );
    // Nor can a GET (a link or an image).
    assert_eq!(http(port, "GET", "/api/local/quit", None).0, 405);
    assert!(app.exits_within(1).is_none(), "the app stopped");
    let (status, body) = http(port, "POST", "/api/local/quit", Some(&own));
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"ok\":true"), "{body}");
    let status = app.exits_within(10).expect("the app is still running");
    assert!(status.success(), "{status}");
    // The port is free again.
    TcpListener::bind(("127.0.0.1", port)).unwrap();
}
