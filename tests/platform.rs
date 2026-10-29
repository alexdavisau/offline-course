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

/// A grandchild that outlives its parent (`start /b` detaches `ping` from
/// `cmd`, which then exits) is still in the tree's Job Object, so ending
/// the tree ends it. Runs in CI (Task 12); not executable on Linux.
#[cfg(windows)]
#[test]
fn job_end_kills_children() {
    use platform::process::{is_alive, ProcessTree};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    let mut command = Command::new("cmd");
    command
        .args(["/c", "start", "/b", "ping", "-n", "60", "127.0.0.1"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let (mut child, tree) = ProcessTree::spawn(&mut command).unwrap();
    let leader = child.id();

    // Wait for ping to join the job (anything other than cmd itself).
    let deadline = Instant::now() + Duration::from_secs(10);
    let others = loop {
        let others: Vec<u32> = tree
            .job_pids()
            .into_iter()
            .filter(|&p| p != leader)
            .collect();
        if !others.is_empty() {
            break others;
        }
        assert!(Instant::now() < deadline, "ping never started in the job");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(others.iter().any(|&p| is_alive(p)), "{others:?}");

    tree.end(Duration::from_millis(500));
    let _ = child.wait();
    tree.mark_reaped();
    let deadline = Instant::now() + Duration::from_secs(2);
    for pid in others {
        while is_alive(pid) {
            assert!(Instant::now() < deadline, "{pid} still alive");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    assert!(tree.job_pids().is_empty(), "{:?}", tree.job_pids());
}

/// Terminal lessons on Windows run a usable WSL distribution, else PowerShell
/// without its profile. Runs in CI (Task 12).
#[cfg(all(windows, feature = "local"))]
#[test]
fn course_shell_on_windows_is_wsl_or_powershell() {
    let shell = trainer::pty::course_shell();
    if platform::wsl_available() {
        assert_eq!(shell.program, "wsl.exe");
        // An interactive shell: no command, so no `--exec`.
        assert_eq!(shell.args.len(), 2, "{:?}", shell.args);
        assert!(
            !shell.args.iter().any(|a| a == "--exec"),
            "{:?}",
            shell.args
        );
        assert_eq!(shell.args[0], "-d");
        assert!(
            !shell.args[1].starts_with("docker-desktop"),
            "{:?}",
            shell.args
        );
    } else {
        assert_eq!(shell.program, "powershell.exe");
        assert_eq!(shell.args, ["-NoLogo", "-NoProfile"]);
    }
}

/// Off Windows there is never a `wsl.exe` to use.
#[cfg(not(windows))]
#[test]
fn wsl_is_never_available_off_windows() {
    assert!(!platform::wsl_available());
}

#[test]
fn to_wsl_path_translates_drive_paths() {
    use std::path::Path;
    let t = |s: &str| platform::to_wsl_path(Path::new(s));
    assert_eq!(t(r"C:\Users\a\x"), "/mnt/c/Users/a/x");
    assert_eq!(t("D:/work/m"), "/mnt/d/work/m");
    assert_eq!(t(r"c:\"), "/mnt/c/");
    assert_eq!(t("C:"), "/mnt/c");
    assert_eq!(t("/home/a"), "/home/a");
    assert_eq!(t("relative/x"), "relative/x");
    assert_eq!(t(r"\\server\share\x"), r"\\server\share\x");
    assert_eq!(t("C:x"), "C:x");
}

#[cfg(not(windows))]
#[test]
fn resolve_program_is_identity_off_windows() {
    let argv: Vec<String> = ["python3", "x.py", "sh", r"C:\a"]
        .map(String::from)
        .to_vec();
    assert_eq!(platform::resolve_program(&argv), argv);
    assert_eq!(platform::resolve_program(&[]), Vec::<String>::new());
}

/// `wsl.exe` pipes its own messages as UTF-16LE (Plan 10 Task 9): a tool
/// check reading them as UTF-8 would see NULs between the letters and find
/// no version. Only output from `wsl.exe` is read that way.
#[test]
fn wsl_exe_output_in_utf16le_reads_as_text() {
    use std::ffi::OsStr;
    let version = "WSL version: 2.3.26.0\r\nKernel version: 5.15.167.4-1\r\n";
    let mut bytes = vec![0xff, 0xfe];
    bytes.extend(version.encode_utf16().flat_map(|u| u.to_le_bytes()));
    for program in ["wsl.exe", "WSL.EXE", r"C:\Windows\System32\wsl.exe", "wsl"] {
        assert_eq!(
            platform::output_text(OsStr::new(program), &bytes),
            version,
            "{program}"
        );
    }
    // A Linux program's UTF-8 through WSL, and any other program, unchanged.
    let linux = "Linux 5.15.167.4-microsoft-standard-WSL2\n";
    assert_eq!(
        platform::output_text(OsStr::new("wsl.exe"), linux.as_bytes()),
        linux
    );
    let lossy = String::from_utf8_lossy(&bytes).into_owned();
    assert_eq!(platform::output_text(OsStr::new("nvim"), &bytes), lossy);
}
