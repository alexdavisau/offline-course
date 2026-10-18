//! A second process reading `progress.db` while the app runs (`trainer
//! sync-audit`, `sqlite3`, a backup) must never cost the app its writes
//! (Task 9 review C1). Nothing may open the database file outside SQLite:
//! on POSIX, closing any descriptor to a file drops every fcntl lock the
//! process holds on it, and the outside reader then deletes the WAL that
//! the app is still writing to.
//!
//! Each role runs as a real `trainer` process on a free 127.0.0.1 port
//! with a scratch data directory.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

const BIN: &str = env!("CARGO_BIN_EXE_trainer");
const MODULES: &str = "tests/fixtures_sync";
const PASSWORD: &str = "a long enough test passphrase";

/// A running `trainer` and the port it answers on.
struct App {
    child: Child,
    port: u16,
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl App {
    /// Starts `trainer <args>` and waits for the line naming its address.
    fn start(args: &[&str], ready: &str) -> App {
        Self::try_start(args, ready).unwrap_or_else(|e| panic!("trainer exited: {e}"))
    }

    /// [`start`](Self::start), or the app's stderr if it exits first.
    fn try_start(args: &[&str], ready: &str) -> Result<App, String> {
        let mut child = Command::new(BIN)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // Drained on its own thread so the app never blocks on a full pipe;
        // read back only when the app exits before it's ready.
        let mut err = child.stderr.take().unwrap();
        let stderr = std::thread::spawn(move || {
            let mut text = String::new();
            let _ = err.read_to_string(&mut text);
            text
        });
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut line = String::new();
        let port = loop {
            assert!(Instant::now() < deadline, "trainer never said {ready:?}");
            line.clear();
            if out.read_line(&mut line).unwrap() == 0 {
                let _ = child.wait();
                return Err(stderr.join().unwrap_or_default());
            }
            if let Some(rest) = line.trim().strip_prefix(ready) {
                let addr = rest
                    .trim()
                    .trim_start_matches("http://")
                    .trim_end_matches('/');
                break addr.rsplit(':').next().unwrap().parse().unwrap();
            }
        };
        // Keep draining stdout so the app never blocks on a full pipe.
        std::thread::spawn(move || {
            let mut sink = Vec::new();
            let _ = out.read_to_end(&mut sink);
        });
        Ok(App { child, port })
    }

    /// `trainer serve` on a free port. `--public-origin` must name the port
    /// up front, so it can't be `--bind …:0`: a port picked free here can be
    /// taken by another test before the app binds it, so an app that exits
    /// with "address in use" is started again on a new port, up to 3 times.
    fn serve_on_a_free_port(dir: &str) -> App {
        let mut last = String::new();
        for _ in 0..3 {
            let bind = format!("127.0.0.1:{}", free_port());
            let origin = format!("http://{bind}");
            let args = [
                "serve",
                "--data-dir",
                dir,
                "--modules",
                MODULES,
                "--bind",
                &bind,
                "--public-origin",
                &origin,
            ];
            match Self::try_start(&args, "Training server is listening on") {
                Ok(app) => return app,
                Err(e) if e.contains("in use") => last = e,
                Err(e) => panic!("trainer serve exited: {e}"),
            }
        }
        panic!("no free port after 3 tries: {last}");
    }

    /// Stops it the hard way: committed writes must survive that too.
    fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    /// One HTTP/1.1 request; returns the status, `Set-Cookie` and JSON body.
    fn send(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Option<Value>,
    ) -> (u16, Option<String>, Value) {
        let host = format!("127.0.0.1:{}", self.port);
        let mut req = format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{host}\r\nConnection: close\r\n"
        );
        if let Some(c) = cookie {
            req.push_str(&format!("Cookie: {c}\r\n"));
        }
        let body = body.map(|b| b.to_string()).unwrap_or_default();
        if !body.is_empty() {
            req.push_str("Content-Type: application/json\r\n");
        }
        req.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
        let mut s = TcpStream::connect(&host).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut raw = String::new();
        s.read_to_string(&mut raw).unwrap();
        let (head, rest) = raw.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        let cookie = head
            .lines()
            .find_map(|l| {
                l.strip_prefix("set-cookie: ")
                    .or_else(|| l.strip_prefix("Set-Cookie: "))
            })
            .map(|c| c.split(';').next().unwrap().to_string());
        // Bodies may be chunked: take the JSON between the outer braces.
        let json = match (rest.find(['{', '[']), rest.rfind(['}', ']'])) {
            (Some(a), Some(b)) if b >= a => {
                serde_json::from_str(&rest[a..=b]).unwrap_or(Value::Null)
            }
            _ => Value::Null,
        };
        (status, cookie, json)
    }

    fn check(&self, cookie: Option<&str>, answer: &str) {
        let (status, _, v) = self.send(
            "POST",
            "/api/lessons/sync/02-answer/check",
            cookie,
            Some(json!({ "answer": answer })),
        );
        assert_eq!(status, 200, "{v}");
    }
}

/// `trainer sync-audit` in its own process: the event count.
fn audit(data: &Path, learner: &str) -> usize {
    let out = Command::new(BIN)
        .args(["sync-audit", "--data-dir"])
        .arg(data)
        .args(["--learner", learner])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    text.lines()
        .find_map(|l| l.strip_prefix("events: "))
        .unwrap()
        .parse()
        .unwrap()
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Writes, an outside read, more writes, an outside read, a hard stop and a
/// restart: every write is seen by the reader and survives the restart.
fn writes_survive(
    start: impl Fn() -> App,
    sign_in: impl Fn(&App) -> (Option<String>, String),
    data: &Path,
) {
    let app = start();
    let (cookie, learner) = sign_in(&app);
    app.check(cookie.as_deref(), "hello"); // attempt + passed
    assert_eq!(audit(data, &learner), 2);
    app.check(cookie.as_deref(), "nope"); // attempt
    app.check(cookie.as_deref(), "hello"); // attempt + passed
    assert_eq!(audit(data, &learner), 5, "the reader sees the later writes");
    assert_eq!(audit(data, &learner), 5);
    app.kill();
    assert_eq!(
        audit(data, &learner),
        5,
        "nothing lost when the app stopped"
    );

    let app = start();
    let (cookie, again) = sign_in(&app);
    assert_eq!(again, learner);
    app.check(cookie.as_deref(), "nope");
    app.kill();
    assert_eq!(audit(data, &learner), 6, "nothing lost across the restart");
}

#[test]
fn second_reader_does_not_lose_writes_local() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().to_str().unwrap().to_string();
    let start = || {
        App::start(
            &[
                "local",
                "--port",
                "0",
                "--modules",
                MODULES,
                "--data-dir",
                &dir,
            ],
            "Training is running at",
        )
    };
    let sign_in = |app: &App| {
        let (status, _, v) = app.send("GET", "/api/learner", None, None);
        if status == 200 {
            return (None, v["id"].as_str().unwrap().to_string());
        }
        let (status, _, v) = app.send("POST", "/api/learner", None, Some(json!({"name": "Alex"})));
        assert_eq!(status, 200, "{v}");
        (None, v["id"].as_str().unwrap().to_string())
    };
    writes_survive(start, sign_in, data.path());
}

#[test]
fn second_reader_does_not_lose_writes_server() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path().to_str().unwrap().to_string();
    let mut create = Command::new(BIN)
        .args(["serve", "--data-dir", &dir, "--modules", MODULES])
        .args(["--create-admin", "admin", "--password-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    create
        .stdin
        .take()
        .unwrap()
        .write_all(format!("{PASSWORD}\n").as_bytes())
        .unwrap();
    let out = create.wait_with_output().unwrap();
    assert!(out.status.success());
    let admin = String::from_utf8(out.stdout).unwrap().trim().to_string();

    // A new port at each start (the restart too): the origin goes with it.
    let start = || App::serve_on_a_free_port(&dir);
    let sign_in = |app: &App| {
        let (status, cookie, v) = app.send(
            "POST",
            "/api/login",
            None,
            Some(json!({"username": "admin", "password": PASSWORD})),
        );
        assert!(matches!(status, 200 | 204), "{status} {v}");
        assert!(cookie.is_some(), "a session cookie");
        (cookie, admin.clone())
    };
    writes_survive(start, sign_in, data.path());
}
