//! `GET /api/pty/{id}/{key}`: a lesson's terminal or Neovim session over WebSocket.
//! `POST /api/pty/{id}/{key}/ready` is its trust preflight (see `trust`),
//! and runs a lesson's pending `[setup]` before the pane connects.
//!
//! Client → server: binary frames are input bytes; text frames are
//! `{"resize":{"cols":c,"rows":r}}`. Server → client: binary frames are output;
//! when the child exits, a text frame `{"exited":code}` and then a close.
//! The child is killed (and reaped) when the socket closes first.

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::mpsc;

use super::api::{internal, io_error, learner, local_only, Target};
use super::trust::{refuse_untrusted, Action};
use super::{error, ApiError, AppState};
use crate::module::{Lesson, WorkArea};
use crate::nvim::{lesson_env, no_system_dirs, NvimConfig, NO_LOG};
use crate::pty::{clean_env, course_shell, CourseShell, PtySession};

/// How long, in total, to keep forwarding output after the child exits. A
/// background job may never stop writing; the exit frame must still go out.
const DRAIN: Duration = Duration::from_millis(500);

/// Neovim on `file`. `bg` is the page's scheme ("light" or "dark"): with it,
/// Neovim picks its matching default colours and leaves the background to the
/// terminal, which is painted in the theme's ground. Anything else is ignored.
/// `cfg` is the lesson's `nvim_config`: `Lesson` drops `--clean` and nothing
/// else, so Neovim loads the working copy's config (see `environment`).
/// Those `-c` commands run after `init.lua`, so in lesson mode they still
/// override a learner's colour scheme in the pane.
pub(super) fn nvim_command(
    file: &str,
    bg: Option<&str>,
    cfg: NvimConfig,
    shell: &CourseShell,
) -> Vec<String> {
    let mut cmd = vec!["nvim".to_string()];
    // `--clean`: the learner's own config can't remap what a lesson
    // teaches. A lesson-mode config is the lesson's own, so it's loaded.
    if cfg == NvimConfig::Clean {
        cmd.push("--clean".to_string());
    }
    // `-n`: no swap file, so Reset or Reopen never meets E325.
    cmd.push("-n".to_string());
    // `:!` and `:terminal` run the course shell too (Neovim splits 'shell' on
    // spaces), so the learner's zshrc and aliases stay out of those as well.
    cmd.push("--cmd".to_string());
    cmd.push(shell_setting(&shell.command().join(" ")));
    if let Some(bg) = bg.filter(|b| matches!(*b, "light" | "dark")) {
        for c in [
            format!("set background={bg}"),
            "highlight Normal guibg=NONE ctermbg=NONE".to_string(),
        ] {
            cmd.push("-c".to_string());
            cmd.push(c);
        }
    }
    cmd.push("--".to_string());
    cmd.push(file.to_string());
    cmd
}

/// `let &shell = '<shell>'`, quoted as a Vim string (a `'` is doubled).
fn shell_setting(shell: &str) -> String {
    format!("let &shell = '{}'", shell.replace('\'', "''"))
}

/// A terminal lesson's command: the course shell (never a login shell, never
/// the learner's own `$SHELL`), so no startup file runs.
pub(super) fn terminal_command(shell: &CourseShell) -> Vec<String> {
    shell.command()
}

/// The child's environment: the allowlist from `clean_env`. A terminal gets
/// the course prompt. A clean-mode Neovim also keeps the app's
/// `XDG_*_HOME` (`--clean` reads no config from them), but its
/// `XDG_CONFIG_DIRS` and `XDG_DATA_DIRS` point at the never-made folder
/// `cwd/.xdg-none`, so no system, Homebrew or terminal plugin loads
/// (`crate::nvim::no_system_dirs`), and it writes no log (`NO_LOG`). A
/// lesson-mode Neovim keeps none of the app's XDG_* and gets the sandbox in
/// its working copy `cwd` instead (`crate::nvim::lesson_env`, the same
/// folders its checks see).
fn environment(
    l: &Lesson,
    cwd: &std::path::Path,
    shell: &CourseShell,
) -> std::io::Result<Vec<(String, String)>> {
    Ok(match (l.work_area, l.nvim_config) {
        (WorkArea::Terminal, _) => clean_env(shell, true, &[]),
        (WorkArea::Neovim, NvimConfig::Lesson) => {
            let mut env = clean_env(shell, false, &[]);
            env.extend(lesson_env(cwd)?);
            env
        }
        _ => {
            let mut env = clean_env(shell, false, &["XDG_"]);
            env.retain(|(k, _)| k != "XDG_CONFIG_DIRS" && k != "XDG_DATA_DIRS");
            env.extend(no_system_dirs(&std::path::absolute(cwd)?));
            let (var, value) = NO_LOG;
            env.push((var.to_string(), value.to_string()));
            env
        }
    })
}

/// The command behind a lesson's work area; 400 for lessons without a PTY.
fn command(l: &Lesson, bg: Option<&str>, shell: &CourseShell) -> Result<Vec<String>, ApiError> {
    match l.work_area {
        WorkArea::Terminal => Ok(terminal_command(shell)),
        WorkArea::Neovim => match l.editable.first() {
            Some(file) => Ok(nvim_command(file, bg, l.nvim_config, shell)),
            None => Err(error(
                StatusCode::BAD_REQUEST,
                "this Neovim lesson has no editable file",
            )),
        },
        _ => Err(error(
            StatusCode::BAD_REQUEST,
            "this lesson has no terminal session",
        )),
    }
}

#[derive(Deserialize)]
pub(super) struct SessionQuery {
    bg: Option<String>,
}

pub(super) async fn session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    Query(q): Query<SessionQuery>,
    ws: Result<WebSocketUpgrade, WebSocketUpgradeRejection>,
) -> Result<Response, ApiError> {
    // No lesson's terminal runs on the server (design §3.6).
    if state.is_server() {
        return Err(local_only());
    }
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    // Before the upgrade and before the working copy: the second line of
    // defence behind `ready`, since a browser can't read a refused
    // upgrade's 409.
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Neovim)?;
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Setup)?;
    // Resolved once per session; on Windows it may run `wsl.exe`, so off
    // the async workers.
    let shell = tokio::task::spawn_blocking(course_shell)
        .await
        .map_err(internal)?;
    let cmd = command(t.lesson(), q.bg.as_deref(), &shell)?;
    let ws = match ws {
        Ok(ws) => ws,
        Err(rejection) => return Ok(rejection.into_response()),
    };
    // Set up already by `ready`, unless the page skipped it.
    let cwd = prepare(&state, &who.id, &t).await?;
    // Spawn before upgrading so a missing program is a plain HTTP error.
    let env = environment(t.lesson(), &cwd, &shell).map_err(internal)?;
    let pty = PtySession::spawn_clean(&cmd, &cwd, 80, 24, &env).map_err(internal)?;
    Ok(ws.on_upgrade(move |socket| bridge(socket, pty)))
}

/// `POST /api/pty/{id}/{key}/ready`: whether the pane may open. 204, or
/// 409 with `needs_trust` when opening it would run a downloaded module's
/// code that isn't trusted yet (a lesson-mode Neovim's config, or a
/// terminal lesson's setup); the page asks, trusts and tries again before
/// it connects. A terminal lesson with a pending setup is set up here
/// (AUTHORING section 8.1.1), so the learner never sees the terminal
/// before it: 422 with the reason when the setup fails. Records no
/// progress.
pub(super) async fn ready(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    // Answers as the socket does on the server (design §3.6).
    if state.is_server() {
        return Err(local_only());
    }
    let t = Target::find(&state, &headers, &id, &key)?;
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Neovim)?;
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Setup)?;
    if t.lesson().setup.is_some() {
        let who = learner(&state, &headers)?;
        prepare(&state, &who.id, &t).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// The learner's working copy, set up ([`crate::workspace::Workspace::prepare`]),
/// off the async workers: a setup runs a program. A failed setup is 422
/// with its reason, for the panel to show.
async fn prepare(state: &AppState, who: &str, t: &Target) -> Result<std::path::PathBuf, ApiError> {
    use crate::workspace::PrepareError;
    let (ws, who, t) = (state.workspace.clone(), who.to_string(), t.clone());
    tokio::task::spawn_blocking(move || ws.prepare(&who, t.module(), t.lesson()))
        .await
        .map_err(internal)?
        .map_err(|e| match e {
            PrepareError::Io(e) => io_error(e),
            e @ PrepareError::Setup(_) => error(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        })
}

#[derive(Deserialize)]
struct Resize {
    resize: Size,
}

#[derive(Deserialize)]
struct Size {
    cols: u16,
    rows: u16,
}

enum End {
    Exited(Option<u32>),
    SocketClosed,
}

async fn bridge(mut socket: WebSocket, pty: PtySession) {
    let pty = Arc::new(pty);

    // Output: blocking reads on a thread, bounded so a slow socket throttles the child.
    let (out_tx, mut out_rx) = mpsc::channel::<Vec<u8>>(64);
    let mut reader = pty.reader();
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        // Ends at EOF/EIO once the terminal closes, or when the bridge stops listening.
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 || out_tx.blocking_send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });

    // Input: unbounded so a child that stops reading cannot stall output forwarding.
    let (in_tx, mut in_rx) = mpsc::unbounded_channel::<Bytes>();
    let mut writer = pty.writer();
    let writer_thread = std::thread::spawn(move || {
        while let Some(bytes) = in_rx.blocking_recv() {
            if writer
                .write_all(&bytes)
                .and_then(|_| writer.flush())
                .is_err()
            {
                break;
            }
        }
    });

    let mut waiter = tokio::task::spawn_blocking({
        let pty = pty.clone();
        move || pty.wait()
    });

    let end = loop {
        tokio::select! {
            msg = socket.recv() => match msg {
                Some(Ok(Message::Binary(bytes))) => {
                    let _ = in_tx.send(bytes);
                }
                Some(Ok(Message::Text(text))) => {
                    if let Ok(Resize { resize }) = serde_json::from_str(text.as_str()) {
                        let _ = pty.resize(resize.cols, resize.rows);
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break End::SocketClosed,
                Some(Ok(_)) => {} // ping/pong are answered by axum
            },
            Some(chunk) = out_rx.recv() => {
                if socket.send(Message::Binary(chunk.into())).await.is_err() {
                    break End::SocketClosed;
                }
            }
            code = &mut waiter => break End::Exited(code.ok().flatten()),
        }
    };

    if let End::Exited(code) = end {
        // Forward output still in flight (bounded overall), then report the exit.
        let deadline = tokio::time::Instant::now() + DRAIN;
        while let Ok(Some(chunk)) = tokio::time::timeout_at(deadline, out_rx.recv()).await {
            if socket.send(Message::Binary(chunk.into())).await.is_err() {
                break;
            }
        }
        let exited = json!({ "exited": code }).to_string();
        let _ = socket.send(Message::Text(exited.into())).await;
        let _ = socket.send(Message::Close(None)).await;
    }

    // Kill the child (if still running) and any background jobs left on the
    // terminal, then reap: no zombie, and the reader thread reaches EOF.
    let killer = pty.clone();
    let _ = tokio::task::spawn_blocking(move || killer.kill()).await;
    if !waiter.is_finished() {
        let _ = waiter.await;
    }

    // Stop the writer and wait for it.
    drop(in_tx);
    drop(out_rx);
    let _ = tokio::task::spawn_blocking(move || writer_thread.join()).await;
}

#[cfg(test)]
mod tests {
    use super::{environment, nvim_command, shell_setting, terminal_command};
    use crate::module::{load_module, WorkArea};
    use crate::nvim::{lesson_env, NvimConfig};
    use crate::pty::course_shell;
    use std::path::Path;

    fn course_shell_setting() -> String {
        shell_setting(&crate::pty::course_shell().command().join(" "))
    }

    #[test]
    fn neovim_runs_the_course_shell_for_bang_and_terminal() {
        let cmd = nvim_command("notes.txt", None, NvimConfig::Clean, &course_shell());
        let at = cmd
            .iter()
            .position(|a| *a == course_shell_setting())
            .expect("shell set");
        assert_eq!(cmd[at - 1], "--cmd");
        if cfg!(target_os = "macos") {
            assert_eq!(cmd[at], "let &shell = '/bin/zsh -f'");
        }
        assert_eq!(
            shell_setting("/odd'path/sh"),
            "let &shell = '/odd''path/sh'"
        );
    }

    #[test]
    fn terminal_runs_the_course_shell_not_a_login_shell() {
        let cmd = terminal_command(&course_shell());
        assert_eq!(cmd, crate::pty::course_shell().command());
        assert!(!cmd.iter().any(|a| a == "-l"), "{cmd:?}");
    }

    #[test]
    fn neovim_follows_the_page_background() {
        for bg in ["light", "dark"] {
            let cmd = nvim_command("notes.txt", Some(bg), NvimConfig::Clean, &course_shell());
            let set = format!("set background={bg}");
            let at = cmd.iter().position(|a| *a == set).expect("background set");
            assert_eq!(cmd[at - 1], "-c");
            // The theme's own ground shows through, so the panel matches.
            assert!(
                cmd.iter().any(|a| a.contains("highlight Normal")),
                "{cmd:?}"
            );
            assert_eq!(cmd[cmd.len() - 2..], ["--", "notes.txt"]);
        }
    }

    #[test]
    fn unknown_background_is_left_to_neovim() {
        for bg in [None, Some("blue"), Some("light|set shell=x")] {
            let cmd = nvim_command("notes.txt", bg, NvimConfig::Clean, &course_shell());
            let shell = course_shell_setting();
            assert_eq!(
                cmd,
                ["nvim", "--clean", "-n", "--cmd", &shell, "--", "notes.txt"],
                "{bg:?}"
            );
        }
    }

    /// Lesson mode loads the working copy's config: no `--clean`, and
    /// nothing else added to or taken from the clean-mode command.
    #[test]
    fn lesson_mode_drops_only_clean() {
        let shell = course_shell_setting();
        let file = "config/nvim/init.lua";
        assert_eq!(
            nvim_command(file, None, NvimConfig::Lesson, &course_shell()),
            ["nvim", "-n", "--cmd", &shell, "--", file]
        );
        let cmd = nvim_command(file, Some("dark"), NvimConfig::Lesson, &course_shell());
        assert_eq!(
            cmd,
            [
                "nvim",
                "-n",
                "--cmd",
                &shell,
                "-c",
                "set background=dark",
                "-c",
                "highlight Normal guibg=NONE ctermbg=NONE",
                "--",
                file
            ]
        );
        assert!(!cmd.iter().any(|a| a == "--clean"), "{cmd:?}");
    }

    fn neovim_lesson(cfg: NvimConfig) -> crate::module::Lesson {
        let m = load_module(Path::new("tests/fixtures/mini")).unwrap();
        let mut l = m.lesson("02-file").unwrap().clone();
        l.work_area = WorkArea::Neovim;
        l.nvim_config = cfg;
        l
    }

    /// Lesson mode keeps none of the app's XDG_* and sets exactly the six
    /// sandbox variables. Clean mode keeps the app's `XDG_*_HOME` but never
    /// its system folders, and turns Neovim's log off.
    #[test]
    fn lesson_mode_environment_is_the_sandbox() {
        let work = Path::new("work/learner/m/k");
        let env = environment(&neovim_lesson(NvimConfig::Lesson), work, &course_shell()).unwrap();
        let mut xdg: Vec<_> = env
            .iter()
            .filter(|(k, _)| k.starts_with("XDG_"))
            .cloned()
            .collect();
        let mut want = lesson_env(work).unwrap();
        xdg.sort();
        want.sort();
        assert_eq!(xdg, want);

        let shell = crate::pty::course_shell();
        let mut want = crate::pty::clean_env(&shell, false, &["XDG_"]);
        want.retain(|(k, _)| k != "XDG_CONFIG_DIRS" && k != "XDG_DATA_DIRS");
        let none = std::path::absolute(work)
            .unwrap()
            .join(".xdg-none")
            .to_string_lossy()
            .into_owned();
        want.push(("XDG_CONFIG_DIRS".to_string(), none.clone()));
        want.push(("XDG_DATA_DIRS".to_string(), none));
        let (log, off) = crate::nvim::NO_LOG;
        want.push((log.to_string(), off.to_string()));
        assert_eq!(
            environment(&neovim_lesson(NvimConfig::Clean), work, &course_shell()).unwrap(),
            want
        );
    }

    /// Whatever the app has, a clean-mode Neovim never gets the system
    /// folders, and no Neovim the pane starts in clean mode writes a log.
    #[test]
    fn clean_mode_drops_the_app_s_system_folders() {
        let work = tempfile::tempdir().unwrap();
        let env = environment(
            &neovim_lesson(NvimConfig::Clean),
            work.path(),
            &course_shell(),
        )
        .unwrap();
        let get = |var: &str| -> Vec<&str> {
            env.iter()
                .filter(|(k, _)| k == var)
                .map(|(_, v)| v.as_str())
                .collect()
        };
        let none = work.path().join(".xdg-none");
        for var in ["XDG_CONFIG_DIRS", "XDG_DATA_DIRS"] {
            assert_eq!(get(var), [none.to_str().unwrap()], "{var}");
        }
        // NO_LOG is `NVIM_LOG_FILE=/dev/null` (a literal here would read as
        // a route to tests/roles.rs).
        let (log, off) = crate::nvim::NO_LOG;
        assert_eq!(get(log), [off]);
        // A terminal is not Neovim, and keeps no XDG_* at all.
        let mut l = neovim_lesson(NvimConfig::Clean);
        l.work_area = WorkArea::Terminal;
        let env = environment(&l, work.path(), &course_shell()).unwrap();
        assert!(!env.iter().any(|(k, _)| k.starts_with("XDG_")), "{env:?}");
    }
}
