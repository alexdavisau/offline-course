//! The one place that knows which OS it is on: the home folder, the browser
//! launcher, the SSH tunnel hint, processes, the course shell and WSL.
//! Everything else asks this module.

use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub mod app_launcher;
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

/// `p` with every 8.3 short component (`RUNNER~1`) written out in full, on
/// Windows; `p` itself when it has none, doesn't exist, or on Unix (which
/// has no short names). Neovim reads a `~` inside a path as a wildcard when
/// it lists the runtime path, and a folder listing holds only long names,
/// so under a short-named folder no plugin, `pack/` package or `require`
/// target is ever found (Windows CI, where `TEMP` is `C:\Users\RUNNER~1\...`).
/// Unlike `canonicalize`, no link is followed and no `\\?\` prefix appears.
pub fn long_path(p: &std::path::Path) -> PathBuf {
    os::long_path(p)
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

/// Where the lessons are, when `--modules` isn't given: the first of these
/// that is a folder. `<exe dir>/modules` (the plain archives, Windows),
/// `<exe dir>/../share/offline-course/modules` (Linux packages),
/// `<exe dir>/../Resources/modules` (the macOS app), then `modules` in the current folder (a
/// checkout). The same layouts as the built-in Python's runtime. An explicit
/// `flag` is strict: it is used as given, found or not. `Err` names every
/// path tried.
pub fn choose_modules(
    flag: Option<&std::path::Path>,
    exe: Option<&std::path::Path>,
) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    choose_modules_in(flag, exe, &cwd)
}

/// [`choose_modules`] with the current folder given, so the lookup is pure.
pub fn choose_modules_in(
    flag: Option<&std::path::Path>,
    exe: Option<&std::path::Path>,
    cwd: &std::path::Path,
) -> Result<PathBuf, String> {
    if let Some(flag) = flag {
        return Ok(flag.to_path_buf());
    }
    let mut tried: Vec<PathBuf> = Vec::new();
    if let Some(dir) = exe.and_then(std::path::Path::parent) {
        tried.push(dir.join("modules"));
        tried.push(dir.join("../share/offline-course/modules"));
        tried.push(dir.join("../Resources/modules"));
    }
    tried.push(cwd.join("modules"));
    if let Some(found) = tried.iter().find(|p| p.is_dir()) {
        return Ok(found.clone());
    }
    let list: Vec<String> = tried.iter().map(|p| p.display().to_string()).collect();
    Err(format!(
        "no lessons folder found (tried {}); pass --modules <dir>",
        list.join(", ")
    ))
}

#[cfg(test)]
mod choose_modules_tests {
    use super::choose_modules_in;
    use std::fs;
    use std::path::Path;

    fn mk(root: &Path, rel: &str) {
        fs::create_dir_all(root.join(rel)).unwrap();
    }

    #[test]
    fn explicit_flag_is_strict() {
        let t = tempfile::tempdir().unwrap();
        mk(t.path(), "app/bin/modules");
        mk(t.path(), "cwd/modules");
        let exe = t.path().join("app/bin/trainer");
        let flag = t.path().join("nowhere");
        let cwd = t.path().join("cwd");
        assert_eq!(
            choose_modules_in(Some(&flag), Some(&exe), &cwd).unwrap(),
            flag
        );
    }

    #[test]
    fn lookup_order_beside_share_resources_cwd() {
        let t = tempfile::tempdir().unwrap();
        let exe = t.path().join("app/bin/trainer");
        let cwd = t.path().join("cwd");
        mk(t.path(), "app/bin");
        mk(t.path(), "cwd/modules");
        assert_eq!(
            choose_modules_in(None, Some(&exe), &cwd).unwrap(),
            cwd.join("modules")
        );
        mk(t.path(), "app/Resources/modules");
        assert_eq!(
            choose_modules_in(None, Some(&exe), &cwd).unwrap(),
            t.path().join("app/bin/../Resources/modules")
        );
        mk(t.path(), "app/share/offline-course/modules");
        assert_eq!(
            choose_modules_in(None, Some(&exe), &cwd).unwrap(),
            t.path().join("app/bin/../share/offline-course/modules")
        );
        mk(t.path(), "app/bin/modules");
        assert_eq!(
            choose_modules_in(None, Some(&exe), &cwd).unwrap(),
            t.path().join("app/bin/modules")
        );
    }

    #[test]
    fn only_cwd_modules_exists() {
        let t = tempfile::tempdir().unwrap();
        mk(t.path(), "app/bin");
        mk(t.path(), "cwd/modules");
        let exe = t.path().join("app/bin/trainer");
        let cwd = t.path().join("cwd");
        assert_eq!(
            choose_modules_in(None, Some(&exe), &cwd).unwrap(),
            cwd.join("modules")
        );
    }

    #[test]
    fn nothing_found_names_the_paths_tried() {
        let t = tempfile::tempdir().unwrap();
        mk(t.path(), "app/bin");
        mk(t.path(), "cwd");
        let exe = t.path().join("app/bin/trainer");
        let cwd = t.path().join("cwd");
        let e = choose_modules_in(None, Some(&exe), &cwd).unwrap_err();
        let exe_dir = t.path().join("app/bin").display().to_string();
        assert!(e.contains(&exe_dir), "{e}");
        assert!(e.contains("share/offline-course/modules"), "{e}");
        assert!(e.contains("Resources/modules"), "{e}");
        assert!(
            e.contains(&cwd.join("modules").display().to_string()),
            "{e}"
        );
    }
}
