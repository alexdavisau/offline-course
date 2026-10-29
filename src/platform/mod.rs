//! The one place that knows which OS it is on: the home folder, the browser
//! launcher, the SSH tunnel hint, processes, the course shell and WSL.
//! Everything else asks this module.

use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

mod launch;
pub mod process;
pub mod shell;
mod wsl;

pub use launch::{plan_native, plan_windows, Dirs, Launch, WINDOWS_KEPT_ENV};
pub use wsl::to_wsl_path;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as os;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as os;

/// The OS family this app runs on, as a setup lesson's page compares it
/// with the learner's practice OS (design section 3.4): `windows`, `macos`,
/// or `linux` for every other Unix (the browser can't tell the Linux
/// distributions apart either).
pub fn os_family() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// The learner's home folder: `HOME` on Unix; `USERPROFILE`, then
/// `HOMEDRIVE` plus `HOMEPATH`, on Windows.
pub fn home_dir() -> Option<PathBuf> {
    os::home_dir()
}

/// The program and arguments that open `url` in the default browser.
pub fn browser_command(url: &str) -> Vec<String> {
    os::browser_command(url)
}

/// Starts the default browser on `url` and does not wait for it.
pub fn open_browser(url: &str) -> io::Result<()> {
    let argv = browser_command(url);
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // On Windows, `cmd` gets CREATE_NO_WINDOW, so no console window flashes
    // when the app runs without a console of its own.
    os::no_console_window(&mut command);
    let mut child = command.spawn()?;
    // Reap the launcher so it never lingers as a zombie.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Over SSH (`SSH_CONNECTION` set), the tunnel command and URL for reaching
/// the app from the learner's own machine. `<this host>` is the server
/// address (third field of `SSH_CONNECTION`), as no portable hostname source
/// exists without a new crate.
pub fn ssh_tunnel_hint(env: &dyn Fn(&str) -> Option<String>, port: u16) -> Option<String> {
    let conn = env("SSH_CONNECTION")?;
    let host = conn.split_whitespace().nth(2).unwrap_or("<this host>");
    let user = env("USER")
        .or_else(|| env("USERNAME"))
        .unwrap_or_else(|| "<user>".to_string());
    Some(format!(
        "No browser here? From your own machine run:\n  ssh -L {port}:127.0.0.1:{port} {user}@{host}\nthen browse http://127.0.0.1:{port}"
    ))
}

/// A `DirBuilder` that creates folders with Unix permission bits `mode`
/// (before the umask). Windows has no such bits, so `mode` is ignored there.
pub fn dir_builder(mode: u32) -> std::fs::DirBuilder {
    let mut b = std::fs::DirBuilder::new();
    os::set_dir_mode(&mut b, mode);
    b
}

/// Whether WSL has a distribution a learner can work in: `wsl.exe --list
/// --quiet` exits 0 within 5 s and names one other than Docker Desktop's.
/// Always false off Windows. A yes is remembered for the app's lifetime; a
/// no for 60 s, as the learner may be installing one meanwhile. May run
/// `wsl.exe`, so async code calls it through `spawn_blocking`.
pub fn wsl_available() -> bool {
    os::wsl_available()
}

/// Whether a lesson's processes keep the app's variable `name` because the
/// OS needs it, beyond `crate::process::allowlisted`'s own list: on Windows
/// `SystemRoot`, `ComSpec`, `TEMP` and the like (compared ignoring case, as
/// Windows does), without which PowerShell and many programs fail. None
/// elsewhere.
pub fn os_keeps_env(name: &str) -> bool {
    os::KEPT_ENV.iter().any(|k| k.eq_ignore_ascii_case(name))
}

/// `argv` as this OS must run it. Identity on macOS and Linux. On Windows,
/// `python3` becomes `py -3` (or `python` without the launcher on PATH), and
/// `sh` runs in the course's WSL distribution as `wsl.exe -d <name> --exec sh`, with
/// absolute Windows path arguments translated by [`to_wsl_path`]; with no
/// usable distribution `sh` is left as it is. Deliberately, any absolute
/// drive path is translated, not only those under the working copy, as the
/// function takes no folder to compare with. May run `wsl.exe` the first
/// time, so async code calls it through `spawn_blocking`.
pub fn resolve_program(argv: &[String]) -> Vec<String> {
    os::resolve_program(argv)
}

/// A spawned program's stdout or stderr as text: lossy UTF-8, except that
/// output from `wsl.exe` itself (`program`, as [`prepare_command`] mapped
/// it), which is UTF-16LE when it is the program's own message, is read as
/// UTF-16LE when its bytes show it. Only Windows maps a program to
/// `wsl.exe`, so elsewhere this is plain lossy UTF-8.
pub fn output_text(program: &std::ffi::OsStr, bytes: &[u8]) -> String {
    // The last part of a path, a backslash counting as a separator too.
    let path = program.to_string_lossy().to_ascii_lowercase();
    let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
    let from_wsl = matches!(name, "wsl.exe" | "wsl");
    wsl::output_text(from_wsl, bytes)
}

/// What to spawn for a command check or Run: the program mapped for this OS
/// ([`resolve_program`]) and `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR`
/// expanded in the arguments and in `env`'s values. When `sh` is routed to
/// WSL the folders are in WSL form and `WSLENV` carries the check's `env`
/// keys and the three folder variables across. Same `wsl.exe` caveat as
/// [`resolve_program`].
pub fn prepare_command(
    argv: &[String],
    env: &std::collections::BTreeMap<String, String>,
    dirs: Dirs,
) -> Launch {
    os::prepare_command(argv, env, dirs)
}
