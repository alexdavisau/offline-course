//! A second `trainer local` on a busy port: when the program there is this
//! app, it says so (and opens the browser on it with `--open`) and exits 0;
//! anything else is still the bind error (final review I2).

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
