#![cfg(feature = "local")]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::progress::ProgressStore;
use trainer::pty::PtySession;
use trainer::web::{app, AppState, SharedModules};

// --- PtySession ---------------------------------------------------------
//
// The child is `trainer-test-helper` (src/bin), so these run on every OS:
// a Unix pseudo-terminal, or ConPTY on Windows (design section 8).

/// The helper program, then `steps` (see src/bin/trainer-test-helper.rs).
fn helper(steps: &[&str]) -> Vec<String> {
    std::iter::once(env!("CARGO_BIN_EXE_trainer-test-helper").to_string())
        .chain(steps.iter().map(|s| s.to_string()))
        .collect()
}

/// Everything the terminal prints, as chunks, read on a thread of its own.
fn output_of(pty: &PtySession) -> mpsc::Receiver<Vec<u8>> {
    let mut reader = pty.reader();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0u8; 1024];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    rx
}

#[test]
fn pty_echo() {
    let dir = tempfile::tempdir().unwrap();
    let pty = PtySession::spawn_inherit_env_for_tests(&helper(&["echo-stdin"]), dir.path(), 80, 24)
        .unwrap();
    let rx = output_of(&pty);
    let mut w = pty.writer();
    // Enter is a carriage return, as the page's terminal sends it.
    w.write_all(b"hi-pty\r").unwrap();
    w.flush().unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut out = String::new();
    while !out.contains("got:hi-pty") {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(chunk) => out.push_str(&String::from_utf8_lossy(&chunk)),
            Err(_) => panic!("got:hi-pty not seen within 5 s; got {out:?}"),
        }
    }
    pty.kill();
    assert!(pty.wait().is_some());
}

#[test]
fn pty_exit_code() {
    let dir = tempfile::tempdir().unwrap();
    let pty = PtySession::spawn_inherit_env_for_tests(&helper(&["exit", "3"]), dir.path(), 80, 24)
        .unwrap();
    let _rx = output_of(&pty);
    assert_eq!(pty.wait(), Some(3));
}

/// Ending a session ends what its program started too: a process group on
/// Unix, the Job Object on Windows (the child joins it once spawned, so it
/// waits a moment before starting its own child).
#[test]
fn pty_kill_ends_the_whole_tree() {
    let dir = tempfile::tempdir().unwrap();
    let (bg, fg) = (dir.path().join("bg"), dir.path().join("fg"));
    let steps = [
        "sleep",
        "300",
        "spawn",
        "[",
        "pidfile",
        bg.to_str().unwrap(),
        "sleep",
        "600000",
        "]",
        "pidfile",
        fg.to_str().unwrap(),
        "sleep",
        "600000",
    ];
    let pty = PtySession::spawn_inherit_env_for_tests(&helper(&steps), dir.path(), 80, 24).unwrap();
    let _rx = output_of(&pty);
    let pid = |p: &Path| {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Some(n) = std::fs::read_to_string(p)
                .ok()
                .and_then(|s| s.trim().parse::<u32>().ok())
            {
                return n;
            }
            assert!(Instant::now() < deadline, "{} never written", p.display());
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    let (bg, fg) = (pid(&bg), pid(&fg));
    assert!(trainer::platform::process::is_alive(bg));
    pty.kill();
    assert!(pty.wait().is_some());
    for (what, pid) in [("background child", bg), ("program", fg)] {
        let deadline = Instant::now() + Duration::from_secs(3);
        while trainer::platform::process::is_alive(pid) {
            assert!(Instant::now() < deadline, "{what} {pid} still running");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

// --- Route guards (in-process) -----------------------------------------

const HOST: &str = "127.0.0.1:4747";
const ORIGIN: &str = "http://127.0.0.1:4747";

fn state(modules_dir: &Path, data: &Path, port: u16) -> AppState {
    let (modules, load_errors) = load_modules(modules_dir);
    let modules = Arc::new(SharedModules::new(modules, load_errors));
    AppState::local(modules, data, port, None).unwrap()
}

fn upgrade(path: &str, origin: &str) -> Request<Body> {
    Request::get(path)
        .header("host", HOST)
        .header("origin", origin)
        .header("connection", "upgrade")
        .header("upgrade", "websocket")
        .header("sec-websocket-version", "13")
        .header("sec-websocket-key", "dGhlIHNhbXBsZSBub25jZQ==")
        .body(Body::empty())
        .unwrap()
}

async fn status_of(st: AppState, req: Request<Body>) -> StatusCode {
    app(st).oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn ws_rejects_foreign_origin() {
    let data = tempfile::tempdir().unwrap();
    let st = state(Path::new("tests/fixtures"), data.path(), 4747);
    st.store.create_learner("Alex").unwrap();
    let req = upgrade("/api/pty/mini/01-hello", "https://evil.example");
    assert_eq!(status_of(st, req).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn ws_requires_learner() {
    let data = tempfile::tempdir().unwrap();
    let st = state(Path::new("tests/fixtures"), data.path(), 4747);
    let req = upgrade("/api/pty/mini/01-hello", ORIGIN);
    assert_eq!(status_of(st, req).await, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn ws_rejects_non_pty_work_area() {
    let data = tempfile::tempdir().unwrap();
    let st = state(Path::new("tests/fixtures"), data.path(), 4747);
    st.store.create_learner("Alex").unwrap();
    // 01-hello is an `answer` lesson: no PTY behind it.
    let req = upgrade("/api/pty/mini/01-hello", ORIGIN);
    assert_eq!(status_of(st, req).await, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn ws_rejects_neovim_without_editable() {
    let modules = smoke_modules(&[("01-vim", "neovim", "", "", "")]);
    let data = tempfile::tempdir().unwrap();
    let st = state(modules.path(), data.path(), 4747);
    st.store.create_learner("Alex").unwrap();
    let req = upgrade("/api/pty/smoke/01-vim", ORIGIN);
    assert_eq!(status_of(st, req).await, StatusCode::BAD_REQUEST);
}

// --- Live smoke: real `trainer local`, raw WebSocket client --------------

/// A temp module `smoke` with one chapter holding the given lessons:
/// (key, work_area, editable, extra front-matter line, starter text).
/// An empty starter text means "text\n".
fn smoke_modules(lessons: &[(&str, &str, &str, &str, &str)]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let m = root.path().join("smoke");
    std::fs::create_dir_all(m.join("01-basics")).unwrap();
    std::fs::write(
        m.join("module.toml"),
        "id = \"smoke\"\nversion = \"0.1.0\"\ntitle = \"Smoke\"\nkind = \"tech\"\nsummary = \"PTY smoke test.\"\n",
    )
    .unwrap();
    std::fs::write(m.join("01-basics/_chapter.md"), "# Basics\n").unwrap();
    for (key, area, editable, front, starter) in lessons {
        let dir = m.join("01-basics").join(key);
        std::fs::create_dir_all(&dir).unwrap();
        let editable_line = if editable.is_empty() {
            String::new()
        } else {
            let file = dir.join(editable);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            let text = if starter.is_empty() {
                "text\n"
            } else {
                starter
            };
            std::fs::write(file, text).unwrap();
            format!("editable = [\"{editable}\"]\n")
        };
        // A table (`[run]`) goes after the plain keys.
        let (front, table) = match *front {
            "" => (String::new(), String::new()),
            f if f.starts_with('[') => (String::new(), format!("{f}\n")),
            f => (format!("{f}\n"), String::new()),
        };
        std::fs::write(
            dir.join("lesson.md"),
            format!(
                "+++\nwork_area = \"{area}\"\n{front}{editable_line}{table}\n[check]\ntype = \"answer\"\nexpected = \"x\"\n+++\n# Shell\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nUse the shell.\n\n## Check\n\nAnswer `x`.\n"
            ),
        )
        .unwrap();
    }
    root
}

struct Server {
    child: Child,
    port: u16,
    _modules: tempfile::TempDir,
    _data: tempfile::TempDir,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start_server() -> Server {
    start_server_with(&[])
}

fn start_server_with(env: &[(&str, &Path)]) -> Server {
    let env: Vec<(&str, &std::ffi::OsStr)> = env.iter().map(|(k, v)| (*k, v.as_os_str())).collect();
    start_server_env(&env)
}

fn start_server_env(env: &[(&str, &std::ffi::OsStr)]) -> Server {
    try_start_server_on(0, env).unwrap()
}

/// Starts `trainer local` on `port` (0: the server picks a free one) and
/// returns once it is serving, or an error if it never starts.
fn try_start_server_on(port: u16, env: &[(&str, &std::ffi::OsStr)]) -> Result<Server, String> {
    let modules = smoke_modules(&[
        ("01-shell", "terminal", "", "", ""),
        ("02-vim", "neovim", "notes.txt", "", ""),
        (
            "03-cfg",
            "neovim",
            "config/nvim/init.lua",
            "nvim_config = \"lesson\"",
            "vim.fn.writefile({\"lesson\"}, \"marker.txt\")\n",
        ),
        (
            "04-lua",
            "editor",
            "main.lua",
            "[run]\ncmd = [\"nvim\", \"--clean\", \"-l\", \"main.lua\"]",
            "print(\"hi from lua\")\n",
        ),
    ]);
    let data = tempfile::tempdir().unwrap();
    ProgressStore::open(&data.path().join("progress.db"))
        .unwrap()
        .create_learner("Alex")
        .unwrap();
    // The tests pass port 0, and the bound port is read from the server's own
    // output. Picking a free port here and passing it on raced with the other
    // tests, which could be handed the same port: the loser's server exited,
    // and its test then talked to another test's server.
    let mut child = Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["local", "--port", &port.to_string(), "--modules"])
        .arg(modules.path())
        .arg("--data-dir")
        .arg(data.path())
        .env("SHELL", "/bin/sh")
        .envs(env.iter().copied())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    let port: u16 = loop {
        line.clear();
        if out.read_line(&mut line).unwrap() == 0 {
            let _ = child.wait();
            return Err("server did not start".into());
        }
        if let Some(url) = line
            .trim()
            .strip_prefix("Training is running at http://127.0.0.1:")
        {
            break url.trim_end_matches('/').parse().unwrap();
        }
    };
    // Keep reading, so a chatty server never blocks on a full pipe.
    std::thread::spawn(move || std::io::copy(&mut out, &mut std::io::sink()));
    Ok(Server {
        child,
        port,
        _modules: modules,
        _data: data,
    })
}

/// A server that can't bind its port must be reported, never handed back:
/// a test given such a server would talk to whatever holds the port, such as
/// another test's server with other modules, data and environment.
#[test]
fn server_helper_reports_a_server_that_cannot_bind() {
    let held = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = held.local_addr().unwrap().port();
    if let Ok(mut srv) = try_start_server_on(port, &[]) {
        panic!(
            "the helper returned a server on a port it could not bind (child: {:?})",
            srv.child.try_wait()
        );
    }
}

/// A raw WebSocket client on a test server's `port`.
struct Ws {
    s: TcpStream,
    port: u16,
}

/// How long Neovim may take to draw its first screen. Far more than it
/// needs warm (well under a second), because the first run after a build
/// is slower: 5 s was once too little (Plan 1h final review N2).
const FIRST_SCREEN: Duration = Duration::from_secs(15);

/// The last `n` bytes of `out`, for a failure message.
fn tail(out: &str, n: usize) -> &str {
    let mut at = out.len().saturating_sub(n);
    while !out.is_char_boundary(at) {
        at += 1;
    }
    &out[at..]
}

enum Frame {
    Text(String),
    Binary(Vec<u8>),
    Close,
}

impl Ws {
    fn connect(port: u16, path: &str) -> Ws {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        write!(
            s,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\n\
             Connection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n"
        )
        .unwrap();
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            s.read_exact(&mut b).unwrap();
            head.push(b[0]);
        }
        let head = String::from_utf8_lossy(&head);
        assert!(head.starts_with("HTTP/1.1 101"), "{head}");
        Ws { s, port }
    }

    fn send(&mut self, opcode: u8, payload: &[u8]) {
        let mask = [0x37u8, 0xfa, 0x21, 0x3d];
        let mut f = vec![0x80 | opcode];
        assert!(payload.len() < 126);
        f.push(0x80 | payload.len() as u8);
        f.extend_from_slice(&mask);
        f.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        self.s.write_all(&f).unwrap();
    }

    fn recv(&mut self) -> Frame {
        self.try_recv().unwrap()
    }

    fn try_recv(&mut self) -> std::io::Result<Frame> {
        let mut h = [0u8; 2];
        self.s.read_exact(&mut h)?;
        let mut len = (h[1] & 0x7f) as usize;
        if len == 126 {
            let mut l = [0u8; 2];
            self.s.read_exact(&mut l)?;
            len = u16::from_be_bytes(l) as usize;
        } else if len == 127 {
            let mut l = [0u8; 8];
            self.s.read_exact(&mut l)?;
            len = u64::from_be_bytes(l) as usize;
        }
        let mut payload = vec![0u8; len];
        self.s.read_exact(&mut payload)?;
        Ok(match h[0] & 0x0f {
            1 => Frame::Text(String::from_utf8(payload).unwrap()),
            2 => Frame::Binary(payload),
            8 => Frame::Close,
            op => panic!("unexpected opcode {op}"),
        })
    }

    /// Reads output until `done(output)` holds, with at most 5 s between
    /// frames; panics on a text or close frame, or a timeout.
    fn read_until(&mut self, done: impl Fn(&str) -> bool) -> String {
        self.read_until_by(done, None)
    }

    /// Waits for Neovim's first screen, which shows `want`, for up to
    /// [`FIRST_SCREEN`] in all.
    fn first_screen(&mut self, want: &str) -> String {
        self.read_until_by(|o| o.contains(want), Some(Instant::now() + FIRST_SCREEN))
    }

    /// [`read_until`](Self::read_until), or with a `deadline` for the whole
    /// wait instead of the 5 s per frame.
    fn read_until_by(&mut self, done: impl Fn(&str) -> bool, deadline: Option<Instant>) -> String {
        let mut out = String::new();
        let started = Instant::now();
        while !done(&out) {
            if let Some(d) = deadline {
                let left = d.saturating_duration_since(Instant::now());
                // A zero timeout means "block forever", so never pass one.
                let left = left.max(Duration::from_millis(1));
                self.s.set_read_timeout(Some(left)).unwrap();
            }
            let got = self.try_recv();
            let port = self.port;
            let last = tail(&out, 200);
            match got {
                Ok(Frame::Binary(b)) => out.push_str(&String::from_utf8_lossy(&b)),
                Ok(Frame::Text(t)) => {
                    panic!("server on port {port}: unexpected text frame {t}; last output {last:?}")
                }
                Ok(Frame::Close) => {
                    panic!("server on port {port}: closed early; last output {last:?}")
                }
                Err(e) => panic!(
                    "server on port {port}: {e} after {:?}; last 200 bytes of output {last:?}",
                    started.elapsed()
                ),
            }
        }
        self.s
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        out
    }

    /// Skips output until the text frame, which must arrive `within`; returns it.
    fn exited_frame(&mut self, within: Duration) -> String {
        let deadline = Instant::now() + within;
        loop {
            assert!(Instant::now() < deadline, "no exit frame within {within:?}");
            match self.recv() {
                Frame::Binary(_) => continue,
                Frame::Text(t) => return t,
                Frame::Close => panic!("closed before the exited frame"),
            }
        }
    }
}

// Unix only: it drives the course's POSIX shell (`stty size`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
#[test]
fn ws_terminal_round_trip() {
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");

    ws.send(2, b"echo hi-ws\n");
    ws.read_until(|o| o.matches("hi-ws").count() >= 2);

    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.send(2, b"stty size\n");
    ws.read_until(|o| o.contains("30 100"));

    ws.send(2, b"exit 7\n");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":7}"#);
    assert!(matches!(ws.recv(), Frame::Close));
}

// Unix only: it drives the course's POSIX shell (`kill -0`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
fn alive(pid: &str) -> bool {
    // `kill -0` also succeeds for a zombie, so this checks reaping too.
    Command::new("kill")
        .args(["-0", pid])
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success()
}

#[cfg(unix)]
impl Ws {
    /// Echoes `$var` as `tag=<value> .` and returns the value once the shell prints it.
    /// (The terminal's echo of the command line shows `tag=$var .`, never digits;
    /// the space keeps bash history expansion away from `$!`.)
    fn shell_number(&mut self, tag: &str, var: &str) -> String {
        self.send(2, format!("echo {tag}={var} .\n").as_bytes());
        let marker = format!("{tag}=");
        let digits = |o: &str| -> Option<String> {
            o.split(marker.as_str()).skip(1).find_map(|s| {
                let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
                (!d.is_empty() && s[d.len()..].starts_with(" .")).then_some(d)
            })
        };
        digits(&self.read_until(|o| digits(o).is_some())).unwrap()
    }
}

// Unix only: it drives the course's POSIX shell (`kill -0`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
fn assert_dies(pid: &str, within: Duration, what: &str) {
    let deadline = Instant::now() + within;
    while alive(pid) {
        assert!(
            Instant::now() < deadline,
            "{what} {pid} still alive (or unreaped)"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

// Unix only: it drives the course's POSIX shell (`$$`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
#[test]
fn ws_close_kills_child() {
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");
    let pid = ws.shell_number("pid", "$$");
    assert!(alive(&pid));

    ws.send(8, &[]);
    drop(ws);
    assert_dies(&pid, Duration::from_secs(3), "shell");
}

// Unix only: it drives the course's POSIX shell (`a job that ignores SIGHUP`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
#[test]
fn ws_close_kills_background_job() {
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");
    ws.send(2, b"sleep 600 &\n");
    let bg = ws.shell_number("bg", "$!");
    // A job that ignores SIGHUP survives the shell's own hang-up forwarding.
    ws.send(2, b"sh -c 'trap \"\" HUP; exec sleep 600' &\n");
    let deaf = ws.shell_number("deaf", "$!");
    assert!(alive(&bg) && alive(&deaf));

    ws.send(8, &[]);
    drop(ws);
    assert_dies(&bg, Duration::from_secs(3), "background job");
    assert_dies(&deaf, Duration::from_secs(3), "HUP-ignoring background job");
}

// Unix only: it drives the course's POSIX shell (`a background job with &`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
#[test]
fn exit_frame_sent_despite_chatty_background_job() {
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");
    ws.send(2, b"(while :; do echo x; sleep 0.01; done) &\n");
    let bg = ws.shell_number("bg", "$!");

    // zsh (the course shell on macOS) refuses the first `exit` while a job
    // runs and warns; the second one exits. bash and sh exit at the first.
    ws.send(2, b"exit 3\n");
    ws.send(2, b"exit 3\n");
    let exited = ws.exited_frame(Duration::from_secs(2));
    // Known gap (see task-9 report): a job that outlives a normal shell exit
    // loses the terminal and is not found by `kill`, so clean it up here.
    let _ = Command::new("kill").args(["-KILL", &bg]).status();
    assert_eq!(exited, r#"{"exited":3}"#);
}

/// Needs `nvim` on PATH: `cargo test --test pty -- --ignored`.
/// Windows: the terminal over the socket, with PowerShell as the course
/// shell (no WSL distribution, as on CI): output comes back, the exit code
/// reaches the page, and closing the socket ends the shell. With a WSL
/// distribution the shell is Linux's, whose process ids Windows can't see,
/// so the test says so and stops.
#[cfg(windows)]
#[test]
fn ws_powershell_round_trip_and_close() {
    if trainer::pty::course_shell().kind != trainer::pty::ShellKind::PowerShell {
        eprintln!("skipped: the course shell here is WSL, not PowerShell");
        return;
    }
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");
    // An expression, not `echo`: the line as typed never shows `hi-ws`, so
    // only the output matches. `echo` is Write-Output, whose module a fresh
    // PowerShell must first find and load; on a CI runner, with its long
    // module path, that took over 5 s (ci-measure-3) and then over 30 s
    // (ci-measure-4) with the line already echoed. An expression's value is
    // printed by Out-Default, which is always loaded. The first output still
    // gets 30 s rather than read_until's 5 s per frame, for a cold start.
    ws.send(2, b"'hi' + '-ws'\r");
    ws.read_until_by(
        |o| o.contains("hi-ws"),
        Some(Instant::now() + Duration::from_secs(30)),
    );
    ws.send(2, b"exit 7\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(10)), r#"{"exited":7}"#);
    assert!(matches!(ws.recv(), Frame::Close));

    // A second shell: its process id, then close the socket.
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");
    // The echo shows `"pid=$PID ."`, never digits, so only the output matches.
    ws.send(2, b"\"pid=$PID .\"\r");
    let digits = |o: &str| -> Option<u32> {
        o.split("pid=").skip(1).find_map(|s| {
            let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
            (!d.is_empty() && s[d.len()..].starts_with(" .")).then(|| d.parse().ok())?
        })
    };
    let pid = digits(&ws.read_until(|o| digits(o).is_some())).unwrap();
    assert!(trainer::platform::process::is_alive(pid));
    ws.send(8, &[]);
    drop(ws);
    let deadline = Instant::now() + Duration::from_secs(5);
    while trainer::platform::process::is_alive(pid) {
        assert!(Instant::now() < deadline, "PowerShell {pid} still running");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore]
fn ws_neovim_wq_exits_zero() {
    let srv = start_server();
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    ws.send(2, b"ihello from nvim\x1b:wq\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
}

/// Needs `nvim` on PATH. A killed session must leave no swap file behind, or
/// Reset and Reopen land on Neovim's E325 "ATTENTION" prompt.
#[test]
#[ignore]
fn ws_neovim_creates_no_swap_file() {
    // Hermetic: a user config may already set 'noswapfile'.
    let (state, config) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let srv = start_server_with(&[
        ("XDG_STATE_HOME", state.path()),
        ("XDG_CONFIG_HOME", config.path()),
    ]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    let swap = state.path().join("nvim/swap");
    let files: Vec<_> = std::fs::read_dir(&swap)
        .map(|d| d.map(|e| e.unwrap().file_name()).collect())
        .unwrap_or_default();
    assert!(
        files.is_empty(),
        "swap files in {}: {files:?}",
        swap.display()
    );
}

/// Needs `nvim` on PATH. Lessons start Neovim with `--clean`, so the
/// learner's own config can't remap the keys a lesson teaches.
#[test]
#[ignore]
fn ws_neovim_ignores_user_config() {
    let config = tempfile::tempdir().unwrap();
    let marker = config.path().join("config-was-loaded");
    std::fs::create_dir_all(config.path().join("nvim")).unwrap();
    std::fs::write(
        config.path().join("nvim/init.lua"),
        format!(
            "vim.fn.writefile({{'yes'}}, {:?})\n",
            marker.display().to_string()
        ),
    )
    .unwrap();
    let srv = start_server_with(&[("XDG_CONFIG_HOME", config.path())]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    ws.send(2, b":wq\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    assert!(!marker.exists(), "user init.lua ran");
}

// --- The clean course shell ---------------------------------------------

#[cfg(unix)]
impl Ws {
    /// Sends `cmd`, which must print `tag=<digits> .` with the digits computed
    /// (never typed in `cmd`, whose echo would otherwise match); returns them.
    fn ask(&mut self, tag: &str, cmd: &str) -> String {
        self.send(2, format!("{cmd}\n").as_bytes());
        let marker = format!("{tag}=");
        let digits = |o: &str| -> Option<String> {
            o.split(marker.as_str()).skip(1).find_map(|s| {
                let d: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
                (!d.is_empty() && s[d.len()..].starts_with(" .")).then_some(d)
            })
        };
        digits(&self.read_until(|o| digits(o).is_some())).unwrap()
    }
}

/// Terminal lessons run a fixed course shell with an allowlisted environment:
/// the learner's startup files, vi mode, CDPATH, ENV and history never apply.
// Unix only: it drives the course's POSIX shell (`sh, bash and zsh startup files`); on Windows the
// terminal is PowerShell, or WSL, and `ws_powershell_round_trip_and_close` covers it.
#[cfg(unix)]
#[test]
fn terminal_is_a_clean_course_shell() {
    let shell = trainer::pty::course_shell();
    let home = tempfile::tempdir().unwrap();
    let h = home.path();
    for rc in [
        ".zshrc",
        ".zshenv",
        ".zprofile",
        ".zlogin",
        ".bashrc",
        ".bash_profile",
        ".profile",
        "envfile",
    ] {
        std::fs::write(
            h.join(rc),
            format!(": > \"{}\"\n", h.join(format!("loaded{rc}")).display()),
        )
        .unwrap();
    }
    std::fs::create_dir_all(h.join("cdp/away")).unwrap();
    let (env_file, cdpath, real_hist, pc) = (
        h.join("envfile"),
        h.join("cdp"),
        h.join("real_history"),
        h.join("prompt-command-ran"),
    );
    let pc_cmd = format!(": > {}", pc.display());
    let srv = start_server_env(&[
        ("HOME", h.as_os_str()),
        ("ENV", env_file.as_os_str()),
        ("BASH_ENV", env_file.as_os_str()),
        ("CDPATH", cdpath.as_os_str()),
        ("HISTFILE", real_hist.as_os_str()),
        ("EDITOR", "nvim".as_ref()),
        ("VISUAL", "vi".as_ref()),
        ("PROMPT_COMMAND", pc_cmd.as_ref()),
        ("CLICOLOR_FORCE", "1".as_ref()),
        ("COURSE_TEST_SECRET", "1".as_ref()),
    ]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/01-shell");

    // The course prompt: the folder's name then "$ " (just "$ " for sh).
    let want = match shell.kind {
        trainer::pty::ShellKind::Sh => "$ ".to_string(),
        _ => "01-shell $ ".to_string(),
    };
    ws.read_until(|o| o.contains(&want));

    let dropped = ws.ask(
        "dropped",
        "echo dropped=$((${#EDITOR}+${#VISUAL}+${#CDPATH}+${#ENV}+${#BASH_ENV})) .",
    );
    assert_eq!(
        dropped, "0",
        "EDITOR, VISUAL, CDPATH, ENV or BASH_ENV reached the shell"
    );
    let dropped = ws.ask(
        "dropped2",
        "echo dropped2=$((${#PROMPT_COMMAND}+${#CLICOLOR_FORCE}+${#COURSE_TEST_SECRET})) .",
    );
    assert_eq!(
        dropped, "0",
        "PROMPT_COMMAND, CLICOLOR_FORCE or another variable reached the shell"
    );

    let colour = ws.ask(
        "colour",
        "echo colour=$(test \"$COLORTERM\" = truecolor && echo 4 || echo 3) .",
    );
    assert_eq!(colour, "4", "COLORTERM should be truecolor");

    let kept = ws.ask(
        "kept",
        "echo kept=$(( ${#HOME} > 0 && ${#PATH} > 0 && ${#TERM} > 0 )) .",
    );
    assert_eq!(kept, "1");
    let path = ws.ask(
        "path",
        "echo path=$(case $PATH in /usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin:*) echo 7;; *) echo 8;; esac) .",
    );
    assert_eq!(
        path, "7",
        "PATH should start with the course's minimal list"
    );
    let sh = ws.ask(
        "shellvar",
        &format!(
            "echo shellvar=$(test \"$SHELL\" = {} && echo 5 || echo 6) .",
            shell.program
        ),
    );
    assert_eq!(sh, "5", "SHELL should name the course shell");

    // CDPATH is gone, so `cd away` doesn't jump into $HOME/cdp/away.
    let cd = ws.ask("cd", "cd away 2>/dev/null; echo cd=$? .");
    assert_ne!(cd, "0", "cd followed CDPATH");

    if shell.kind == trainer::pty::ShellKind::Zsh {
        let vi = ws.ask("vi", "echo vi=$(bindkey -lL main | grep -c viins) .");
        assert_eq!(vi, "0", "EDITOR=nvim put zsh in vi mode");
    }

    ws.send(2, b"echo some history; exit 0\n");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    for rc in [
        ".zshrc",
        ".zshenv",
        ".zprofile",
        ".zlogin",
        ".bashrc",
        ".bash_profile",
        ".profile",
        "envfile",
    ] {
        assert!(!h.join(format!("loaded{rc}")).exists(), "{rc} was read");
    }
    assert!(!pc.exists(), "PROMPT_COMMAND ran");
    for hist in [
        real_hist,
        h.join(".zsh_history"),
        h.join(".bash_history"),
        h.join(".sh_history"),
    ] {
        assert!(!hist.exists(), "history written to {}", hist.display());
    }
}

/// Every file called `name` under `dir`.
fn find_files(dir: &Path, name: &str) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            found.extend(find_files(&p, name));
        } else if e.file_name() == name {
            found.push(p);
        }
    }
    found
}

/// Needs `nvim` on PATH. Neovim gets the same allowlisted environment as the
/// terminal, COLORTERM for 24-bit colour, and the course shell for `:!` and
/// `:terminal`.
#[test]
#[ignore]
fn ws_neovim_environment_is_clean() {
    let srv = start_server_env(&[
        ("COURSE_TEST_SECRET", "1".as_ref()),
        ("EDITOR", "vi".as_ref()),
    ]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    ws.send(
        2,
        b":call writefile([$COURSE_TEST_SECRET, $EDITOR, $COLORTERM, &shell], 'env.txt')\r:wq\r",
    );
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    let files = find_files(srv._data.path(), "env.txt");
    assert_eq!(files.len(), 1, "{files:?}");
    let got = std::fs::read_to_string(&files[0]).unwrap();
    let shell = trainer::pty::course_shell().command().join(" ");
    assert_eq!(got, format!("\n\ntruecolor\n{shell}\n"));
    if cfg!(target_os = "macos") {
        assert_eq!(shell, "/bin/zsh -f");
    }
}

// --- nvim_config = "lesson" ---------------------------------------------

/// A server whose app environment points Neovim at a learner config in two
/// ways: `XDG_CONFIG_HOME` (tmp A) and `HOME/.config` (tmp B). Each writes a
/// marker if it ever runs. Returns the server and both folders.
fn start_server_with_user_configs() -> (Server, tempfile::TempDir, tempfile::TempDir) {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    for (init, marker) in [
        (a.path().join("nvim/init.lua"), a.path().join("user-marker")),
        (
            b.path().join(".config/nvim/init.lua"),
            b.path().join("home-marker"),
        ),
    ] {
        std::fs::create_dir_all(init.parent().unwrap()).unwrap();
        std::fs::write(
            &init,
            format!(
                "vim.fn.writefile({{'yes'}}, {:?})\n",
                marker.display().to_string()
            ),
        )
        .unwrap();
    }
    let srv = start_server_with(&[("XDG_CONFIG_HOME", a.path()), ("HOME", b.path())]);
    (srv, a, b)
}

/// Opens `03-cfg`, waits for its `init.lua` on screen, quits with `:qa`, and
/// returns the lesson's working copy (found by the marker its config writes).
fn run_lesson_config_session(srv: &Server) -> std::path::PathBuf {
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/03-cfg");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("init.lua");
    ws.send(2, b":qa\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    let markers = find_files(srv._data.path(), "marker.txt");
    assert_eq!(
        markers.len(),
        1,
        "the lesson's init.lua didn't run: {markers:?}"
    );
    markers[0].parent().unwrap().to_path_buf()
}

/// Needs `nvim` on PATH. `nvim_config = "lesson"` loads the working copy's
/// `config/nvim/init.lua`, and neither of the learner's own configs.
#[test]
#[ignore]
fn ws_neovim_lesson_config_loads_the_lesson_init() {
    let (srv, a, b) = start_server_with_user_configs();
    let work = run_lesson_config_session(&srv);
    assert_eq!(
        std::fs::read_to_string(work.join("marker.txt")).unwrap(),
        "lesson\n"
    );
    assert!(
        !a.path().join("user-marker").exists(),
        "XDG_CONFIG_HOME init.lua ran"
    );
    assert!(
        !b.path().join("home-marker").exists(),
        "~/.config/nvim/init.lua ran"
    );
}

/// Needs `nvim` on PATH. Neovim's own state (shada, log) goes into the
/// working copy's `state/`, never the learner's home (F18).
#[test]
#[ignore]
fn ws_neovim_lesson_state_stays_in_the_working_copy() {
    let (srv, _a, b) = start_server_with_user_configs();
    let work = run_lesson_config_session(&srv);
    let shada = work.join("state/nvim/shada/main.shada");
    assert!(shada.is_file(), "no {}", shada.display());
    assert!(
        !b.path().join(".local").exists(),
        "Neovim wrote under HOME/.local"
    );
}

// --- Clean mode keeps out the system folders and Neovim's log -------------

/// `dir/<sub>/plugin/m.lua`, which writes `dir/<marker>` if it ever runs.
fn marker_plugin(dir: &Path, sub: &str, marker: &str) -> std::path::PathBuf {
    let plugin = dir.join(sub).join("plugin/m.lua");
    std::fs::create_dir_all(plugin.parent().unwrap()).unwrap();
    let marker = dir.join(marker);
    std::fs::write(
        &plugin,
        format!(
            "vim.fn.writefile({{'yes'}}, {:?})\n",
            marker.display().to_string()
        ),
    )
    .unwrap();
    marker
}

/// Needs `nvim` on PATH. A clean-mode pane (every Vim lesson) loads no
/// plugin from the app's `XDG_CONFIG_DIRS` or `XDG_DATA_DIRS`, where
/// `/etc/xdg`, Homebrew's `share/nvim/site` or a terminal's own folder
/// would otherwise add theirs, and still opens the lesson's file.
#[test]
#[ignore]
fn ws_neovim_clean_mode_skips_the_system_folders() {
    let (config_dirs, data_dirs) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let sys_config = marker_plugin(config_dirs.path(), "nvim", "sys-config-marker");
    let sys_data = marker_plugin(data_dirs.path(), "nvim/site", "sys-data-marker");
    let srv = start_server_with(&[
        ("XDG_CONFIG_DIRS", config_dirs.path()),
        ("XDG_DATA_DIRS", data_dirs.path()),
    ]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    ws.send(2, b"ihello\x1b:wq\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    assert!(!sys_config.exists(), "a plugin in XDG_CONFIG_DIRS ran");
    assert!(!sys_data.exists(), "a plugin in XDG_DATA_DIRS ran");
    let notes = find_files(srv._data.path(), "notes.txt");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(std::fs::read_to_string(&notes[0]).unwrap(), "hellotext\n");
}

/// Every `nvim.log` under `dirs`.
fn logs_in(dirs: &[&Path]) -> Vec<std::path::PathBuf> {
    dirs.iter()
        .flat_map(|d| find_files(d, "nvim.log"))
        .collect()
}

/// Needs `nvim` on PATH. A clean-mode pane writes no `nvim.log` into the
/// learner's state folder (the app's `XDG_STATE_HOME`, or `HOME/.local/state`
/// without one). The test client never answers Neovim's terminal query, so
/// Neovim always has a warning to log as it quits.
#[test]
#[ignore]
fn ws_neovim_clean_mode_writes_no_log() {
    let (home, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let srv = start_server_with(&[("HOME", home.path()), ("XDG_STATE_HOME", state.path())]);
    let mut ws = Ws::connect(srv.port, "/api/pty/smoke/02-vim");
    ws.send(1, br#"{"resize":{"cols":100,"rows":30}}"#);
    ws.first_screen("notes.txt");
    ws.send(2, b":wq\r");
    assert_eq!(ws.exited_frame(Duration::from_secs(5)), r#"{"exited":0}"#);
    let logs = logs_in(&[home.path(), state.path(), srv._data.path()]);
    assert!(logs.is_empty(), "Neovim wrote its log: {logs:?}");
}

/// `POST path` to the server on `port`, as the page does: the status and body.
fn post(port: u16, path: &str) -> (u16, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    write!(
        s,
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\n\
         Content-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
    )
    .unwrap();
    let mut raw = String::new();
    s.read_to_string(&mut raw).unwrap();
    let (head, body) = raw.split_once("\r\n\r\n").unwrap();
    let status = head.split(' ').nth(1).unwrap().parse().unwrap();
    (status, body.to_string())
}

/// Needs `nvim` on PATH. An editor Lua lesson's **Run**
/// (`nvim --clean -l main.lua`) writes no `nvim.log`: its environment has no
/// XDG_*, so without `NVIM_LOG_FILE` Neovim opens one under
/// `HOME/.local/state/nvim`.
#[test]
#[ignore]
fn editor_lua_run_writes_no_log() {
    let (home, state) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let srv = start_server_with(&[("HOME", home.path()), ("XDG_STATE_HOME", state.path())]);
    let (status, body) = post(srv.port, "/api/lessons/smoke/04-lua/run");
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("hi from lua"), "the Run didn't run: {body}");
    assert!(
        !home.path().join(".local").exists(),
        "Neovim wrote under HOME/.local"
    );
    let logs = logs_in(&[home.path(), state.path(), srv._data.path()]);
    assert!(logs.is_empty(), "Neovim wrote its log: {logs:?}");
}
