use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use super::shell::{CourseShell, ShellKind};

/// No minimal list: Windows programs live wherever their installers put
/// them, so a lesson's terminal gets the app's own PATH.
pub const MIN_PATH: &[&str] = &[];

pub const PATH_SEPARATOR: &str = ";";

/// What Windows programs expect to find set; PowerShell and Winsock fail
/// without `SystemRoot`.
pub const KEPT_ENV: &[&str] = super::WINDOWS_KEPT_ENV;

/// How long each `wsl.exe --list` may take.
const WSL_PROBE: Duration = Duration::from_secs(5);

pub fn home_dir() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    if let Some(p) = var("USERPROFILE") {
        return Some(PathBuf::from(p));
    }
    let mut p = PathBuf::from(var("HOMEDRIVE")?);
    p.push(var("HOMEPATH")?);
    Some(p)
}

/// `GetLongPathNameW` (see `super::long_path`); `p` unchanged when it fails,
/// as it does for a path that doesn't exist.
pub fn long_path(p: &std::path::Path) -> PathBuf {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::GetLongPathNameW;
    let short: Vec<u16> = p.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buf = vec![0u16; 260];
    for _ in 0..3 {
        // SAFETY: `short` ends in a NUL; `buf` holds `buf.len()` units.
        let n = unsafe { GetLongPathNameW(short.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) }
            as usize;
        if n == 0 {
            break;
        }
        if n < buf.len() {
            buf.truncate(n);
            return PathBuf::from(std::ffi::OsString::from_wide(&buf));
        }
        // Too small: `n` is the size needed, NUL included.
        buf.resize(n, 0);
    }
    p.to_path_buf()
}

/// The URL must not contain cmd metacharacters (& ^ % and so on); fine for the
/// app's 127.0.0.1 URLs.
pub fn browser_command(url: &str) -> Vec<String> {
    ["cmd", "/c", "start", "", url]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

pub fn no_console_window(command: &mut Command) {
    command.creation_flags(CREATE_NO_WINDOW);
}

pub fn set_dir_mode(_b: &mut std::fs::DirBuilder, _mode: u32) {}

pub fn wsl_available() -> bool {
    wsl_distro().is_some()
}

/// How long a "no usable distribution" answer is trusted before asking
/// `wsl.exe` again: the learner may be installing one right now.
const WSL_RETRY: Duration = Duration::from_secs(60);

/// The distribution terminal lessons run (see `super::wsl::pick`). A name
/// is remembered for the app's lifetime, a `None` for `WSL_RETRY`. The
/// lock is held while `wsl.exe` runs, so concurrent callers wait for one
/// answer rather than each starting `wsl.exe`.
pub fn wsl_distro() -> Option<String> {
    static CACHE: Mutex<Option<(Instant, Option<String>)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((asked, found)) = &*cache {
        if found.is_some() || asked.elapsed() < WSL_RETRY {
            return found.clone();
        }
    }
    let found = probe_distro();
    *cache = Some((Instant::now(), found.clone()));
    found
}

/// `wsl.exe --list --quiet` for the usable names, then `--list --verbose`
/// for which one is the default.
fn probe_distro() -> Option<String> {
    let quiet = run_wsl(&["--list", "--quiet"], WSL_PROBE)?;
    let usable = super::wsl::usable_distros(&super::wsl::decode(&quiet));
    if usable.is_empty() {
        return None;
    }
    let verbose = run_wsl(&["--list", "--verbose"], WSL_PROBE).map(|b| super::wsl::decode(&b));
    super::wsl::pick(&usable, verbose.as_deref())
}

/// Runs `wsl.exe` (found in System32 by CreateProcess's own search) with
/// `args` and returns its stdout, or `None` if it cannot start, exits
/// non-zero or outlives `limit` (it is then killed and reaped). Stdout is
/// read on a thread, so a full pipe never stops it exiting or being killed.
fn run_wsl(args: &[&str], limit: Duration) -> Option<Vec<u8>> {
    let mut command = Command::new("wsl.exe");
    command
        .args(args)
        // UTF-8 from WSL builds that know it; `wsl::decode` reads either.
        .env("WSL_UTF8", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    no_console_window(&mut command);
    let mut child = command.spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let read = stdout.read_to_end(&mut out).map(|_| out);
        let _ = tx.send(read);
    });
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    if !status.success() {
        return None;
    }
    // Exited, so the pipe closes unless something it started holds it.
    let left = deadline.saturating_duration_since(Instant::now());
    rx.recv_timeout(left.max(Duration::from_millis(500)))
        .ok()?
        .ok()
}

/// WSL when it has a usable distribution (the Shell course teaches
/// installing one), run as `wsl.exe -d <name>`; else Windows PowerShell,
/// which every supported Windows has, without its profile or banner.
pub fn course_shell() -> CourseShell {
    match wsl_distro() {
        Some(name) => CourseShell::new(
            ShellKind::Wsl,
            "wsl.exe",
            &super::wsl::interactive_args(&name),
        ),
        None => CourseShell::new(
            ShellKind::PowerShell,
            "powershell.exe",
            &["-NoLogo", "-NoProfile"],
        ),
    }
}

/// Whether the `py` launcher is on PATH, looked for once.
fn has_py() -> bool {
    static HAS_PY: OnceLock<bool> = OnceLock::new();
    *HAS_PY.get_or_init(|| super::shell::find_program("py.exe").is_some())
}

/// The distribution `sh` would run in; only asked for when `argv` is `sh`.
fn sh_distro(argv: &[String]) -> Option<String> {
    if argv.first().map(String::as_str) == Some("sh") {
        wsl_distro()
    } else {
        None
    }
}

/// See [`super::resolve_program`]. The launcher is looked for on PATH once.
pub fn resolve_program(argv: &[String]) -> Vec<String> {
    super::launch::route(argv, has_py(), sh_distro(argv).as_deref()).0
}

/// See [`super::prepare_command`].
pub fn prepare_command(
    argv: &[String],
    env: &std::collections::BTreeMap<String, String>,
    dirs: super::Dirs,
) -> super::Launch {
    let inherited = std::env::var("WSLENV").ok();
    super::plan_windows(
        argv,
        env,
        dirs,
        has_py(),
        sh_distro(argv).as_deref(),
        inherited.as_deref(),
    )
}
