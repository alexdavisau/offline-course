use std::path::{Path, PathBuf};
use std::process::Command;

use super::shell::{find_program, CourseShell, ShellKind};

/// Searched first by a lesson's terminal (see `shell::course_path`).
pub const MIN_PATH: &[&str] = &[
    "/usr/local/bin",
    "/opt/homebrew/bin",
    "/usr/bin",
    "/bin",
    "/usr/sbin",
    "/sbin",
];

pub const PATH_SEPARATOR: &str = ":";

/// No variables beyond `crate::process::allowlisted`'s own.
pub const KEPT_ENV: &[&str] = &[];

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
}

/// Unix has no short names (see `super::long_path`).
pub fn long_path(p: &std::path::Path) -> PathBuf {
    p.to_path_buf()
}

pub fn browser_command(url: &str) -> Vec<String> {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    vec![program.to_string(), url.to_string()]
}

pub fn no_console_window(_command: &mut Command) {}

pub fn set_dir_mode(b: &mut std::fs::DirBuilder, mode: u32) {
    std::os::unix::fs::DirBuilderExt::mode(b, mode);
}

pub fn wsl_available() -> bool {
    false
}

pub fn course_shell() -> CourseShell {
    if cfg!(target_os = "macos") && Path::new("/bin/zsh").is_file() {
        return CourseShell::new(ShellKind::Zsh, "/bin/zsh", &["-f"]);
    }
    match find_program("bash") {
        Some(bash) => CourseShell::new(ShellKind::Bash, &bash, &["--noprofile", "--norc"]),
        None => CourseShell::new(ShellKind::Sh, "/bin/sh", &[]),
    }
}

pub fn resolve_program(argv: &[String]) -> Vec<String> {
    argv.to_vec()
}

pub fn prepare_command(
    argv: &[String],
    env: &std::collections::BTreeMap<String, String>,
    dirs: super::Dirs,
) -> super::Launch {
    super::plan_native(argv, env, dirs)
}
