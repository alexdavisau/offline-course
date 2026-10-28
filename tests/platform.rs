use trainer::platform;

#[test]
fn browser_command_is_per_os() {
    let url = "http://127.0.0.1:4747/";
    let cmd = platform::browser_command(url);
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "cmd"
    } else {
        "xdg-open"
    };
    assert_eq!(cmd.first().map(String::as_str), Some(program));
    assert_eq!(cmd.last().map(String::as_str), Some(url));
    if cfg!(windows) {
        assert_eq!(cmd, ["cmd", "/c", "start", "", url]);
    }
}

#[test]
fn ssh_hint_only_over_ssh() {
    let none = |_: &str| None;
    assert_eq!(platform::ssh_tunnel_hint(&none, 4747), None);

    let over_ssh = |k: &str| match k {
        "SSH_CONNECTION" => Some("10.0.0.2 5000 10.0.0.9 22".to_string()),
        "USER" | "USERNAME" => Some("alex".to_string()),
        _ => None,
    };
    let hint = platform::ssh_tunnel_hint(&over_ssh, 4747).expect("hint over ssh");
    assert!(
        hint.contains("ssh -L 4747:127.0.0.1:4747 alex@10.0.0.9"),
        "{hint}"
    );
    assert!(hint.contains("http://127.0.0.1:4747"), "{hint}");
}

#[test]
fn ssh_hint_fallbacks() {
    let hint = |pairs: &[(&str, &str)]| {
        let env = |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.to_string())
        };
        platform::ssh_tunnel_hint(&env, 4747).unwrap()
    };
    let conn = ("SSH_CONNECTION", "10.0.0.2 5000 10.0.0.9 22");

    let no_user = hint(&[conn]);
    assert!(no_user.contains("<user>@10.0.0.9"), "{no_user}");

    let windows = hint(&[conn, ("USERNAME", "sam")]);
    assert!(windows.contains("sam@10.0.0.9"), "{windows}");

    let short = hint(&[("SSH_CONNECTION", "10.0.0.2 5000")]);
    assert!(short.contains("@<this host>"), "{short}");
}

/// A process spawned under a pseudo-terminal reports that terminal: `pts/N`
/// on Linux (where `ps`-style `tty` names never appear), `ttysNNN` on macOS.
#[cfg(all(unix, feature = "local"))]
#[test]
fn terminal_of_parses_pts_names() {
    use portable_pty::{native_pty_system, CommandBuilder, PtySize};
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .unwrap();
    let mut builder = CommandBuilder::new("sleep");
    builder.arg("60");
    let mut child = pair.slave.spawn_command(builder).unwrap();
    let pid = child.process_id().unwrap();
    let name = platform::process::terminal_of(pid);
    let _ = child.kill();
    let _ = child.wait();
    let name = name.expect("sleep under a pty has a terminal");
    let prefix = if cfg!(target_os = "macos") {
        "tty"
    } else {
        "pts/"
    };
    assert!(name.starts_with(prefix), "{name}");
}

/// Ends the shell and its job if the test fails part-way, so a failing
/// assertion never leaves `sleep 60` behind.
#[cfg(unix)]
struct Cleanup {
    child: std::process::Child,
    job: Option<u32>,
    armed: bool,
}

#[cfg(unix)]
impl Drop for Cleanup {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        if let Some(pid) = self.job {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &pid.to_string()])
                .stderr(std::process::Stdio::null())
                .status();
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Whether `pid` is gone: no such process, or (Linux) a zombie, which a
/// container without a reaping init may never collect.
#[cfg(unix)]
fn gone(pid: u32) -> bool {
    let zombie = std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|s| Some(s[s.rfind(')')? + 1..].split_whitespace().next()? == "Z"))
        .unwrap_or(false);
    !platform::process::is_alive(pid) || zombie
}

/// The process-group half of `ProcessTree::end`. The terminal-jobs half
/// (issue #27) is covered by `ws_close_kills_background_job` in
/// `tests/pty.rs`.
#[cfg(unix)]
#[test]
fn tree_end_kills_hup_ignorer() {
    use platform::process::{is_alive, ProcessTree};
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut command = Command::new("sh");
    command
        .args(["-c", r#"trap "" HUP; sleep 60 & echo $!; wait"#])
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    let (child, tree) = ProcessTree::spawn(&mut command).unwrap();
    let mut run = Cleanup {
        child,
        job: None,
        armed: true,
    };
    let shell = run.child.id();
    let mut line = String::new();
    BufReader::new(run.child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let sleep: u32 = line.trim().parse().expect("the job's pid");
    run.job = Some(sleep);
    assert!(is_alive(shell) && is_alive(sleep));

    tree.end(Duration::from_millis(500));
    let _ = run.child.wait();
    let deadline = Instant::now() + Duration::from_secs(2);
    for pid in [shell, sleep] {
        while !gone(pid) {
            assert!(Instant::now() < deadline, "{pid} still alive (or unreaped)");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    run.armed = false;
}
