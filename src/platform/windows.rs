use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

use super::shell::{CourseShell, ShellKind};

/// No minimal list: Windows programs live wherever their installers put
/// them, so a lesson's terminal gets the app's own PATH.
pub const MIN_PATH: &[&str] = &[];

pub const PATH_SEPARATOR: &str = ";";

/// What Windows programs expect to find set; PowerShell and Winsock fail
/// without `SystemRoot`.
pub const KEPT_ENV: &[&str] = &[
    "SystemRoot",
    "SystemDrive",
    "windir",
    "ComSpec",
    "PATHEXT",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "USERNAME",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "CommonProgramW6432",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    "OS",
];

/// How long `wsl.exe --status` may take.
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

pub fn wsl_available() -> bool {
    static FOUND: AtomicBool = AtomicBool::new(false);
    if FOUND.load(Ordering::Relaxed) {
        return true;
    }
    let found = wsl_status_ok(WSL_PROBE);
    if found {
        FOUND.store(true, Ordering::Relaxed);
    }
    found
}

/// Runs `wsl.exe --status` (found in System32 by CreateProcess's own
/// search), killing it after `limit`. A missing `wsl.exe` fails to spawn.
fn wsl_status_ok(limit: Duration) -> bool {
    let mut command = Command::new("wsl.exe");
    command
        .arg("--status")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    no_console_window(&mut command);
    let Ok(mut child) = command.spawn() else {
        return false;
    };
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return false;
            }
        }
    }
}

/// WSL when it is set up (the Shell course teaches installing it), else
/// Windows PowerShell, which every supported Windows has, without its
/// profile or banner.
pub fn course_shell() -> CourseShell {
    if wsl_available() {
        CourseShell::new(ShellKind::Wsl, "wsl.exe", &[])
    } else {
        CourseShell::new(
            ShellKind::PowerShell,
            "powershell.exe",
            &["-NoLogo", "-NoProfile"],
        )
    }
}
