//! The one place that knows which OS it is on: the home folder, the browser
//! launcher, the SSH tunnel hint, processes, the course shell and WSL.
//! Everything else asks this module.

use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub mod process;
pub mod shell;

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as os;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as os;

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

/// Whether WSL is set up: `wsl.exe --status` exits 0 within 5 s. Always
/// false off Windows. A yes is remembered for the app's lifetime; a no is
/// asked again next time, as the learner may install WSL meanwhile.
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
