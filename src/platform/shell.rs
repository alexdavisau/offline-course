//! The course shell a terminal lesson runs, and the PATH its terminal gets.
//! Which shell each OS offers is in the OS modules (`course_shell`).

use std::ffi::OsStr;
use std::path::PathBuf;

/// Which shell a terminal lesson runs. Lessons get a fixed course shell, never
/// the learner's own `$SHELL` with its startup files, so prompts, aliases (an
/// `ls` that adds icons) and key bindings are the same for everyone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellKind {
    Zsh,
    Bash,
    Sh,
    /// Windows: `wsl.exe -d <name>`, a usable WSL distribution's shell.
    Wsl,
    /// Windows without WSL: Windows PowerShell, without its profile.
    PowerShell,
}

/// The course shell: its program, arguments and kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CourseShell {
    pub kind: ShellKind,
    pub program: String,
    pub args: Vec<String>,
}

impl CourseShell {
    pub(super) fn new(kind: ShellKind, program: &str, args: &[&str]) -> CourseShell {
        CourseShell {
            kind,
            program: program.to_string(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }

    /// Program then arguments, as `PtySession::spawn_clean` takes them.
    pub fn command(&self) -> Vec<String> {
        std::iter::once(self.program.clone())
            .chain(self.args.iter().cloned())
            .collect()
    }

    /// The prompt: the working folder's name then `$ ` (sh can only show
    /// `$ `). WSL and PowerShell ignore it: Windows variables reach WSL only
    /// when `WSLENV` names them, and PowerShell draws its own prompt.
    pub fn prompt(&self) -> &'static str {
        match self.kind {
            ShellKind::Zsh => "%1~ $ ",
            ShellKind::Bash => "\\W $ ",
            ShellKind::Sh | ShellKind::Wsl | ShellKind::PowerShell => "$ ",
        }
    }
}

/// The shell terminal lessons run on this OS: `/bin/zsh -f` on macOS (no
/// startup files at all); on Linux `bash --noprofile --norc` when bash is
/// installed, else `/bin/sh` (which reads only `$ENV`, and that is never
/// passed on); on Windows `wsl.exe -d <distribution>` when
/// [`super::wsl_available`], else `powershell.exe -NoLogo -NoProfile`. May
/// run `wsl.exe` on Windows, so async code calls it through `spawn_blocking`.
pub fn course_shell() -> CourseShell {
    super::os::course_shell()
}

/// The first executable `name` on the course PATH (see [`course_path`]).
/// Only Unix looks for its shell by name.
#[cfg_attr(not(unix), allow(dead_code))]
pub(super) fn find_program(name: &str) -> Option<String> {
    find_in(OsStr::new(&course_path()), name)
}

/// The first file `name` in the absolute folders of `path`. A relative entry
/// would resolve against the server's own working folder, so it is skipped.
#[cfg_attr(not(unix), allow(dead_code))]
fn find_in(path: &OsStr, name: &str) -> Option<String> {
    std::env::split_paths(path)
        .filter(|d| d.is_absolute())
        .map(|d| d.join(name))
        .find(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
}

/// The PATH for a lesson's terminal: the OS's minimal list first (on macOS
/// and Linux the usual places, so the course's tools come from there; none
/// on Windows), then the app's own PATH without its relative entries (`.`
/// or `bin` would resolve against whatever folder the shell is in), so
/// NixOS and Guix systems still find theirs.
pub fn course_path() -> String {
    path_from(
        super::os::MIN_PATH,
        &std::env::var_os("PATH").unwrap_or_default(),
    )
}

fn path_from(min: &[&str], app: &OsStr) -> String {
    min.iter()
        .map(PathBuf::from)
        .chain(std::env::split_paths(app).filter(|d| d.is_absolute()))
        .map(|d| d.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(super::os::PATH_SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::{find_in, path_from};
    use std::ffi::OsString;

    fn joined(dirs: &[&str]) -> OsString {
        std::env::join_paths(dirs).unwrap()
    }

    #[test]
    fn relative_path_entries_are_dropped() {
        let min = ["/first", "/second"];
        let sep = super::super::os::PATH_SEPARATOR;
        assert_eq!(path_from(&min, &joined(&[])), min.join(sep));
        let root = env!("CARGO_MANIFEST_DIR");
        assert_eq!(
            path_from(&min, &joined(&["bin", ".", "", root, "./x"])),
            format!("{}{sep}{root}", min.join(sep))
        );
        assert_eq!(path_from(&[], &joined(&["bin", root])), root);
    }

    #[test]
    fn programs_are_only_found_in_absolute_folders() {
        // Tests run in the crate root, which holds Cargo.toml.
        assert_eq!(find_in(&joined(&["."]), "Cargo.toml"), None);
        let root = env!("CARGO_MANIFEST_DIR");
        let found = find_in(&joined(&[".", root]), "Cargo.toml");
        assert_eq!(
            found.map(std::path::PathBuf::from),
            Some(std::path::Path::new(root).join("Cargo.toml"))
        );
    }
}
