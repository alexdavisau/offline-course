//! Which Neovim config a `neovim` lesson starts with, and the sandbox that
//! `nvim_config = "lesson"` runs in. Always compiled: the loader needs
//! `NvimConfig` in every build; only the local build ever spawns Neovim.

use std::path::Path;

/// A lesson's `nvim_config`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NvimConfig {
    /// `nvim --clean`: no config at all, so nothing can remap what a lesson
    /// teaches. The default.
    #[default]
    Clean,
    /// The working copy's own config (`config/nvim/init.lua` and any shipped
    /// plugins), in a sandbox of XDG folders inside the working copy.
    Lesson,
}

/// The four XDG base folders and their folder names inside the working copy.
pub const SANDBOX: [(&str, &str); 4] = [
    ("XDG_CONFIG_HOME", "config"),
    ("XDG_DATA_HOME", "data"),
    ("XDG_STATE_HOME", "state"),
    ("XDG_CACHE_HOME", "cache"),
];

/// What `XDG_CONFIG_DIRS` and `XDG_DATA_DIRS` point at: a folder inside the
/// working copy that is never created, so no system or Homebrew folder
/// (`/etc/xdg`, `/usr/share/nvim/site`, …) joins the runtime path and every
/// machine sees the same one.
pub const NO_SYSTEM_DIRS: &str = ".xdg-none";

/// The six XDG variables for a lesson-mode Neovim, as absolute paths under
/// `work_dir`. The single source for both the work area's Neovim and its
/// checks, so the two always see the same folders. An error when `work_dir`
/// is relative and the current folder can't be read: a relative XDG path
/// would be read from wherever Neovim starts, so it's never handed on.
///
/// On Windows Neovim's data folder is `$XDG_DATA_HOME/nvim-data`, not
/// `$XDG_DATA_HOME/nvim`, so the lessons' `data/nvim/site` (plugins under
/// `pack/`, files `require` finds) would be off the runtime path. There
/// `XDG_DATA_DIRS` names the working copy's `data` folder instead of
/// [`NO_SYSTEM_DIRS`]: Neovim adds `$XDG_DATA_DIRS/nvim/site` to the runtime
/// path and packpath on every OS, so `data/nvim/site` is found as on Linux
/// and macOS, and still no system folder joins.
///
/// The folder is written in its long form ([`sandbox_root`]): under an 8.3
/// short name such as `C:\Users\RUNNER~1` Neovim finds nothing on its
/// runtime path.
pub fn lesson_env(work_dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    let work = sandbox_root(work_dir)?;
    let at = |name: &str| work.join(name).to_string_lossy().into_owned();
    let mut env: Vec<(String, String)> = SANDBOX
        .iter()
        .map(|(var, dir)| (var.to_string(), at(dir)))
        .chain(no_system_dirs(&work))
        .collect();
    if cfg!(windows) {
        for (var, value) in &mut env {
            if var == "XDG_DATA_DIRS" {
                *value = at("data");
            }
        }
    }
    Ok(env)
}

/// `work_dir` as the absolute folder a lesson-mode Neovim and its checks
/// run in: absolute, and on Windows with no 8.3 short component
/// ([`crate::platform::long_path`]). Neovim treats the `~` of a short name
/// (`RUNNER~1`) as a wildcard when it lists `'runtimepath'` and
/// `'packpath'`, and a folder listing has only long names, so every plugin,
/// `pack/` package and `require` under such a folder went missing.
pub fn sandbox_root(work_dir: &Path) -> std::io::Result<std::path::PathBuf> {
    Ok(crate::platform::long_path(&std::path::absolute(work_dir)?))
}

/// `XDG_CONFIG_DIRS` and `XDG_DATA_DIRS`, both set to [`NO_SYSTEM_DIRS`]
/// under `work` (absolute), so no system, Homebrew or terminal folder joins
/// Neovim's runtime path. Lesson mode and clean mode both use it.
pub fn no_system_dirs(work: &Path) -> [(String, String); 2] {
    let none = work.join(NO_SYSTEM_DIRS).to_string_lossy().into_owned();
    ["XDG_CONFIG_DIRS", "XDG_DATA_DIRS"].map(|var| (var.to_string(), none.clone()))
}

/// What every Neovim the app starts gets as `NVIM_LOG_FILE`: Neovim's own
/// log is never written, so a clean-mode pane or a `nvim --clean -l` Run
/// leaves nothing in the learner's `~/.local/state/nvim` (or the app's
/// `XDG_STATE_HOME`).
/// On Windows the null device is `NUL`: `/dev/null` there is a path Neovim
/// can't open, and it then logs to its own state folder.
#[cfg(not(windows))]
pub const NO_LOG: (&str, &str) = ("NVIM_LOG_FILE", "/dev/null");
#[cfg(windows)]
pub const NO_LOG: (&str, &str) = ("NVIM_LOG_FILE", "NUL");

#[cfg(test)]
mod tests {
    use super::{lesson_env, sandbox_root};
    use std::path::Path;

    #[test]
    fn lesson_env_is_six_absolute_folders_in_the_working_copy() {
        let work = tempfile::tempdir().unwrap();
        let env = lesson_env(work.path()).unwrap();
        // On Windows the long form of the temporary folder (sandbox_root).
        let root = sandbox_root(work.path()).unwrap();
        // See lesson_env: Windows reads data/nvim/site through XDG_DATA_DIRS.
        let data_dirs = if cfg!(windows) { "data" } else { ".xdg-none" };
        let want = [
            ("XDG_CONFIG_HOME", "config"),
            ("XDG_DATA_HOME", "data"),
            ("XDG_STATE_HOME", "state"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_CONFIG_DIRS", ".xdg-none"),
            ("XDG_DATA_DIRS", data_dirs),
        ]
        .map(|(k, d)| (k.to_string(), root.join(d).to_string_lossy().into_owned()));
        assert_eq!(env, want);
        // None of them is the learner's own Neovim folders. On Unix the
        // temporary folder is outside HOME; on Windows it is inside the
        // profile (AppData\Local\Temp), so check against Neovim's own
        // folders there (%LOCALAPPDATA%\nvim and nvim-data) instead.
        let own: Vec<std::path::PathBuf> = if cfg!(windows) {
            let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
            if local.is_empty() {
                vec![]
            } else {
                vec![
                    Path::new(&local).join("nvim"),
                    Path::new(&local).join("nvim-data"),
                ]
            }
        } else {
            let home = std::env::var("HOME").unwrap_or_default();
            if home.is_empty() {
                vec![]
            } else {
                vec![home.into()]
            }
        };
        for (k, v) in &env {
            assert!(Path::new(v).is_absolute(), "{k}={v}");
            for o in &own {
                assert!(
                    !Path::new(v).starts_with(o),
                    "{k}={v} is under {}",
                    o.display()
                );
            }
        }
    }

    #[test]
    fn neovim_s_log_goes_nowhere() {
        let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
        assert_eq!(super::NO_LOG, ("NVIM_LOG_FILE", null));
    }

    #[test]
    fn a_relative_working_copy_becomes_absolute() {
        let base = std::env::current_dir().unwrap().join("work/u1/m/k");
        for (k, v) in lesson_env(Path::new("work/u1/m/k")).unwrap() {
            assert!(Path::new(&v).is_absolute(), "{k}={v}");
            assert!(
                Path::new(&v).parent() == Some(base.as_path()),
                "{k}={v} is not in {}",
                base.display()
            );
        }
    }
}
