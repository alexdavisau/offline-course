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
pub fn lesson_env(work_dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    let work = std::path::absolute(work_dir)?;
    let at = |name: &str| work.join(name).to_string_lossy().into_owned();
    Ok(SANDBOX
        .iter()
        .map(|(var, dir)| (var.to_string(), at(dir)))
        .chain(no_system_dirs(&work))
        .collect())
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
pub const NO_LOG: (&str, &str) = ("NVIM_LOG_FILE", "/dev/null");

#[cfg(test)]
mod tests {
    use super::lesson_env;
    use std::path::Path;

    #[test]
    fn lesson_env_is_six_absolute_folders_in_the_working_copy() {
        let work = tempfile::tempdir().unwrap();
        let w = work.path().to_string_lossy().into_owned();
        let env = lesson_env(work.path()).unwrap();
        let want = [
            ("XDG_CONFIG_HOME", "config"),
            ("XDG_DATA_HOME", "data"),
            ("XDG_STATE_HOME", "state"),
            ("XDG_CACHE_HOME", "cache"),
            ("XDG_CONFIG_DIRS", ".xdg-none"),
            ("XDG_DATA_DIRS", ".xdg-none"),
        ]
        .map(|(k, d)| (k.to_string(), format!("{w}/{d}")));
        assert_eq!(env, want);
        let home = std::env::var("HOME").unwrap_or_default();
        for (k, v) in &env {
            assert!(Path::new(v).is_absolute(), "{k}={v}");
            assert!(
                home.is_empty() || !Path::new(v).starts_with(&home),
                "{k}={v} is under HOME"
            );
        }
    }

    #[test]
    fn neovim_s_log_goes_nowhere() {
        assert_eq!(super::NO_LOG, ("NVIM_LOG_FILE", "/dev/null"));
    }

    #[test]
    fn a_relative_working_copy_becomes_absolute() {
        for (k, v) in lesson_env(Path::new("work/u1/m/k")).unwrap() {
            assert!(Path::new(&v).is_absolute(), "{k}={v}");
            assert!(v.contains("work/u1/m/k/"), "{k}={v}");
        }
    }
}
