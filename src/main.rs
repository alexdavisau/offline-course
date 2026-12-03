use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::Context;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "trainer",
    version,
    about = "Offline browser-based training framework",
    after_help = "With no arguments it runs `trainer local --open`, as a double-click on the program does."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the local training app
    Local {
        #[arg(long, default_value_t = 4747)]
        port: u16,
        /// The lessons folder. Without it: `modules` beside the program, in
        /// its package's share or Resources folder, then `./modules`
        #[arg(long)]
        modules: Option<PathBuf>,
        #[arg(long, default_value = "~/.offline-course")]
        data_dir: String,
        /// Open the app in the default browser
        #[arg(long)]
        open: bool,
        /// Reload modules from disk when they change, without a restart
        #[arg(long)]
        watch: bool,
        /// The built-in Python that runs check scripts: python.wasm and
        /// lib/, checked against the hashes this build records. Without it,
        /// $TRAINER_PYTHON_WASI, then the folder the app was installed with
        #[cfg(feature = "sandbox")]
        #[arg(long, value_name = "DIR")]
        sandbox_runtime: Option<PathBuf>,
    },
    /// Run the shared training server (no learner code runs on it)
    Serve(Box<trainer::server::ServeArgs>),
    /// Count a learner's events and digest their ids (read-only, either
    /// role), to compare two stores after sync
    SyncAudit {
        #[arg(long)]
        data_dir: String,
        /// The learner's id: a local profile's, or a server account's
        #[arg(long)]
        learner: String,
    },
    /// Ask a running server whether it is healthy: exits 0 when
    /// `/healthz` answers 200 with `"ok": true`, otherwise 1 (the image's
    /// HEALTHCHECK; distroless has no shell or curl)
    Healthcheck {
        #[arg(long, default_value = "http://127.0.0.1:8747/healthz")]
        url: String,
    },
    /// Copy progress.db while the server runs (SQLite online backup), then
    /// check the copy with `PRAGMA integrity_check`
    Backup {
        #[arg(long)]
        data_dir: String,
        /// The copy to write; its directory is created (0750) if missing
        #[arg(long)]
        to: PathBuf,
    },
    /// Set or clear the server's Kuma push URL (`update-check-push-url`),
    /// the value read from standard input and never echoed; the server
    /// reads it at each check, so no restart is needed
    Secret {
        #[command(subcommand)]
        action: SecretAction,
    },
    /// Validate one or more module paths
    Validate {
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Run the Python and SQL checks in the server's sandbox, as the
        /// server runs them; lessons that can't run there are skipped, by
        /// name (the only mode in the server image)
        #[cfg(feature = "sandbox")]
        #[arg(long, requires = "sandbox_runtime")]
        sandbox: bool,
        /// The sandbox's Python runtime: python.wasm and lib/, checked
        /// against the hashes this build records, as `serve` checks it
        #[cfg(feature = "sandbox")]
        #[arg(long, value_name = "DIR", requires = "sandbox")]
        sandbox_runtime: Option<PathBuf>,
    },
    /// Write module folders as one course package (.zip) for a server's
    /// Import course: each must pass `validate`; dotfiles and __pycache__
    /// are left out
    Pack {
        /// The module folders
        #[arg(required = true)]
        modules: Vec<PathBuf>,
        /// The package to write, e.g. library.zip
        #[arg(long, value_name = "FILE")]
        out: PathBuf,
    },
    /// Run one lesson's check on a folder, as the app's Check does, and
    /// print the outcome as JSON: exits 0 on a pass, 1 on a fail and 2 on a
    /// usage or load error. Copies no starters and touches no data folder
    Check {
        /// The module folder
        module: PathBuf,
        /// The lesson's key
        key: String,
        /// The working copy to check (it must exist)
        #[arg(long)]
        work: PathBuf,
        /// An answer lesson's answer (else the folder's answer.txt)
        #[arg(long)]
        answer: Option<String>,
    },
    /// Make a lesson's working copy in a new or empty folder, as the app
    /// does when the lesson first opens: its starter files, then its
    /// setup. For trying a check with `trainer check`. Exits 0 when done,
    /// 1 when the setup fails and 2 on a usage or load error
    Start {
        /// The module folder
        module: PathBuf,
        /// The lesson's key
        key: String,
        /// The folder to make the working copy in (new or empty)
        #[arg(long)]
        work: PathBuf,
    },
}

#[derive(Subcommand)]
enum SecretAction {
    /// Store NAME from standard input (a terminal doesn't show it)
    Set {
        name: String,
        #[arg(long)]
        data_dir: String,
    },
    /// Remove NAME
    Clear {
        name: String,
        #[arg(long)]
        data_dir: String,
    },
}

/// A secret's value from standard input: typed with echo off at a
/// terminal, else everything piped in (at most 8 KiB), less one trailing
/// newline.
fn read_secret_value() -> anyhow::Result<String> {
    use std::io::{IsTerminal, Read};
    if std::io::stdin().is_terminal() {
        return trainer::server::prompt_hidden_value("Value (not shown): ", "value");
    }
    let mut buf = Vec::new();
    std::io::stdin()
        .lock()
        .take(8 * 1024 + 1)
        .read_to_end(&mut buf)
        .context("cannot read the value from standard input")?;
    if buf.len() > 8 * 1024 {
        anyhow::bail!("the value on standard input is over 8 KiB");
    }
    let mut value = String::from_utf8(buf).context("the value isn't UTF-8 text")?;
    if value.ends_with("\r\n") {
        value.truncate(value.len() - 2);
    } else if value.ends_with('\n') {
        value.pop();
    }
    Ok(value)
}

fn run_secret(action: SecretAction) -> anyhow::Result<String> {
    match action {
        SecretAction::Set { name, data_dir } => {
            let value = read_secret_value()?;
            trainer::courses::secrets::cli_set(&expand_home(&data_dir), &name, &value)?;
            Ok(format!("secret {name} set"))
        }
        SecretAction::Clear { name, data_dir } => {
            trainer::courses::secrets::cli_clear(&expand_home(&data_dir), &name)?;
            Ok(format!("secret {name} cleared"))
        }
    }
}

/// The arguments to parse: `trainer` on its own (a double-click on the
/// program in a file manager, or the Windows zip's trainer.exe) is
/// `trainer local --open`; anything else is left as it is.
fn effective_args(args: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    if args.len() <= 1 {
        let program = args.into_iter().next().unwrap_or_else(|| "trainer".into());
        return vec![program, "local".into(), "--open".into()];
    }
    args
}

fn main() {
    let cli = Cli::parse_from(effective_args(std::env::args_os().collect()));
    match cli.command {
        Command::Local {
            port,
            modules,
            data_dir,
            open,
            watch,
            #[cfg(feature = "sandbox")]
            sandbox_runtime,
        } => {
            #[cfg(not(feature = "sandbox"))]
            let sandbox_runtime: Option<PathBuf> = None;
            let data_dir = expand_home(&data_dir);
            let exe = std::env::current_exe().ok();
            let modules =
                match trainer::platform::choose_modules(modules.as_deref(), exe.as_deref()) {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("error: {e}");
                        std::process::exit(1);
                    }
                };
            if let Err(e) = run_local(port, &modules, &data_dir, open, watch, sandbox_runtime) {
                eprintln!("error: {e:#}");
                std::process::exit(1);
            }
        }
        Command::Serve(args) => {
            if let Err(e) = run_serve(*args) {
                eprintln!("error: {e:#}");
                std::process::exit(1);
            }
        }
        Command::SyncAudit { data_dir, learner } => {
            match trainer::sync::audit(&expand_home(&data_dir), &learner) {
                Ok(a) => {
                    println!("events: {}", a.events);
                    println!("sha256: {}", a.sha256);
                }
                Err(e) => {
                    eprintln!("error: {e:#}");
                    std::process::exit(1);
                }
            }
        }
        Command::Healthcheck { url } => match healthcheck(&url) {
            Ok(()) => println!("healthy"),
            Err(e) => {
                eprintln!("unhealthy: {e:#}");
                std::process::exit(1);
            }
        },
        Command::Secret { action } => match run_secret(action) {
            Ok(line) => println!("{line}"),
            Err(e) => {
                eprintln!("error: {e:#}");
                std::process::exit(1);
            }
        },
        Command::Backup { data_dir, to } => {
            match trainer::progress::backup(&expand_home(&data_dir), &to) {
                Ok(()) => println!("backed up to {}", to.display()),
                Err(e) => {
                    eprintln!("error: {e:#}");
                    std::process::exit(1);
                }
            }
        }
        Command::Validate {
            paths,
            #[cfg(feature = "sandbox")]
            sandbox_runtime,
            ..
        } => {
            #[cfg(feature = "sandbox")]
            let in_sandbox = match sandbox_runtime.as_deref().map(ValidateSandbox::start) {
                None => None,
                Some(Ok(v)) => Some(v),
                Some(Err(e)) => {
                    eprintln!("error: {e:#}");
                    std::process::exit(1);
                }
            };
            let validate = |path: &Path| {
                #[cfg(feature = "sandbox")]
                if let Some(v) = &in_sandbox {
                    let _rt = v.rt.enter();
                    return trainer::validate::validate_module_sandbox(path, &v.sandbox);
                }
                trainer::validate::validate_module(path)
            };
            let (mut failed, mut refused) = (false, false);
            for path in &paths {
                let r = validate(path);
                for d in &r.diagnostics {
                    println!("{d}");
                }
                let id = r.module_id.as_deref().unwrap_or("?");
                for n in &r.notes {
                    println!("note: {id}: {n}");
                }
                if let Some(why) = &r.refused {
                    eprintln!("error: {id}: {why}");
                    refused = true;
                }
                if !r.diagnostics.is_empty() {
                    println!("{} problems", r.diagnostics.len());
                    failed = true;
                } else if r.refused.is_none() {
                    match r.should_fail_checked {
                        0 => println!("ok: {id} — {} lessons", r.lessons_checked),
                        n => println!(
                            "ok: {id} — {} lessons, {n} should-fail answer{}",
                            r.lessons_checked,
                            if n == 1 { "" } else { "s" }
                        ),
                    }
                }
            }
            // As `trainer check`: 2 when code was refused, 1 on problems.
            if refused {
                std::process::exit(2);
            }
            if failed {
                std::process::exit(1);
            }
        }
        Command::Pack { modules, out } => match trainer::courses::pack::pack_to(&modules, &out) {
            Ok(line) => println!("{line}"),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        Command::Check {
            module,
            key,
            work,
            answer,
        } => {
            use trainer::validate::{check_lesson, CheckRefused};
            match check_lesson(&module, &key, &work, answer.as_deref()) {
                Ok(outcome) => {
                    match serde_json::to_string(&outcome) {
                        Ok(json) => println!("{json}"),
                        Err(e) => {
                            eprintln!("error: {e}");
                            std::process::exit(2);
                        }
                    }
                    std::process::exit(if outcome.passed { 0 } else { 1 });
                }
                Err(CheckRefused::Load(diagnostics)) => {
                    for d in &diagnostics {
                        println!("{d}");
                    }
                    println!("{} problems", diagnostics.len());
                    std::process::exit(2);
                }
                Err(CheckRefused::Refused(msg)) => {
                    eprintln!("error: {msg}");
                    std::process::exit(2);
                }
            }
        }
        Command::Start { module, key, work } => {
            use trainer::validate::{start_lesson, CheckRefused, StartError};
            match start_lesson(&module, &key, &work) {
                Ok(()) => println!("ok: {} is ready", work.display()),
                Err(StartError::Setup(msg)) => {
                    eprintln!("error: {msg}");
                    std::process::exit(1);
                }
                Err(StartError::Refused(CheckRefused::Load(diagnostics))) => {
                    for d in &diagnostics {
                        println!("{d}");
                    }
                    println!("{} problems", diagnostics.len());
                    std::process::exit(2);
                }
                Err(StartError::Refused(CheckRefused::Refused(msg))) => {
                    eprintln!("error: {msg}");
                    std::process::exit(2);
                }
            }
        }
    }
}

/// `validate --sandbox`'s sandbox: the recorded runtime only (as `serve`),
/// the plan's defaults, with its scratch
/// slots in a private temporary folder (a one-off run, not a server, so
/// no sized tmpfs), and the async runtime its runs need.
#[cfg(feature = "sandbox")]
struct ValidateSandbox {
    // Dropped in this order: the sandbox, then its scratch folder.
    sandbox: Arc<trainer::sandbox::Sandbox>,
    _scratch: tempfile::TempDir,
    rt: tokio::runtime::Runtime,
}

#[cfg(feature = "sandbox")]
impl ValidateSandbox {
    fn start(runtime: &Path) -> anyhow::Result<Self> {
        // The runtime the server would accept, or none: as `serve` checks.
        trainer::sandbox::verify_runtime(runtime)?;
        let scratch = tempfile::tempdir().context("could not make the sandbox's scratch folder")?;
        let mut cfg = trainer::sandbox::SandboxConfig::new(runtime, scratch.path());
        cfg.dev_scratch = true;
        let sandbox = trainer::sandbox::Sandbox::new(cfg)?;
        let rt = tokio::runtime::Runtime::new()?;
        Ok(Self {
            sandbox,
            _scratch: scratch,
            rt,
        })
    }
}

fn expand_home(p: &str) -> PathBuf {
    match (p.strip_prefix("~"), trainer::platform::home_dir()) {
        (Some(rest), Some(home)) if rest.is_empty() || rest.starts_with(['/', '\\']) => {
            home.join(rest.trim_start_matches(['/', '\\']))
        }
        _ => PathBuf::from(p),
    }
}

/// `GET url` with the sync client: healthy only on 200 with `"ok": true`.
fn healthcheck(url: &str) -> anyhow::Result<()> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (status, body) = rt.block_on(trainer::sync::http::Client::new().request(
        hyper::Method::GET,
        url,
        None,
        None,
    ))?;
    if status != hyper::StatusCode::OK || body.get("ok") != Some(&serde_json::Value::Bool(true)) {
        anyhow::bail!("HTTP {status}: {body}");
    }
    Ok(())
}

fn run_local(
    port: u16,
    modules_dir: &Path,
    data_dir: &Path,
    open: bool,
    watch: bool,
    sandbox_runtime: Option<PathBuf>,
) -> anyhow::Result<()> {
    use trainer::web::{app, AppState, LibrarySource, SharedModules};

    let rt = tokio::runtime::Runtime::new()?;
    // The port first: when this app is already running there, a second
    // launch (a double-click on an app that is open) reuses it.
    let listener = match rt.block_on(tokio::net::TcpListener::bind(("127.0.0.1", port))) {
        Ok(listener) => listener,
        Err(e) => {
            if port != 0 {
                match rt.block_on(running_app(port)) {
                    Some(RunningApp::Healthy(url)) => {
                        println!("Training is already running at {url}");
                        if open {
                            if let Err(e) = trainer::platform::open_browser(&url) {
                                eprintln!("could not open a browser: {e}");
                            }
                        }
                        return Ok(());
                    }
                    Some(RunningApp::Unhealthy(reason)) => anyhow::bail!(
                        "cannot bind 127.0.0.1:{port}: Training is already running on this port \
                         but isn't healthy ({reason}). Quit it (or restart the computer), then \
                         open the app again"
                    ),
                    None => {}
                }
            }
            let busy = e.kind() == std::io::ErrorKind::AddrInUse;
            if busy && port != 0 && rt.block_on(older_app(port)) {
                anyhow::bail!(
                    "cannot bind 127.0.0.1:{port}: an older copy of the app is running \
                     there. Quit it (or restart the computer), then open the app again"
                );
            }
            let context = if busy {
                format!("cannot bind 127.0.0.1:{port}: another program is using this port")
            } else {
                format!("cannot bind 127.0.0.1:{port}")
            };
            return Err(anyhow::Error::new(e).context(context));
        }
    };

    // The modules folder, plus the modules downloaded from a server. They
    // load after the app starts listening (see `load_courses`), so the
    // window opens at once and says "Loading courses…" until they are in.
    let modules = Arc::new(SharedModules::pending(LibrarySource::Local {
        modules_dir: modules_dir.to_path_buf(),
        data_dir: Some(data_dir.to_path_buf()),
    }));

    let modules_dir = modules_dir.to_path_buf();
    let served = rt.block_on(async move {
        // `--port 0` binds a free port; the Host/Origin guard needs the real one.
        let port = listener.local_addr()?.port();
        // Listening already: the built-in Python starts in the background,
        // and a check that comes before it is ready waits for it.
        let sandbox = local_sandbox(sandbox_runtime, data_dir);
        let state = AppState::local(modules.clone(), data_dir, port, sandbox)?;
        // Paired profiles sync at start, every minute and after changes, but
        // only once the courses have loaded: a sync against an empty library
        // would park every pulled file and offer courses already installed.
        // A load that fails leaves sync off until the app is opened again.
        let (loaded_ok, courses_loaded) = tokio::sync::oneshot::channel::<bool>();
        if let Some(sync) = &state.sync {
            let sync = sync.clone();
            tokio::spawn(async move {
                if courses_loaded.await == Ok(true) {
                    sync.run_loop().await;
                } else {
                    eprintln!("sync is off: the courses did not load");
                }
            });
        }
        if watch {
            trainer::watch::spawn(
                modules,
                modules_dir.to_path_buf(),
                trainer::watch::WatchConfig::default(),
            );
        }
        let url = format!("http://127.0.0.1:{port}/");
        println!("Training is running at {url}");
        let loading = (state.modules.clone(), modules_dir.clone());
        tokio::spawn(async move {
            let ok = load_courses(loading.0, loading.1).await;
            // No receiver without a paired profile; nothing to tell then.
            let _ = loaded_ok.send(ok);
        });
        if let Some(hint) = trainer::platform::ssh_tunnel_hint(&|k| std::env::var(k).ok(), port) {
            println!("{hint}");
        }
        if open {
            if let Err(e) = trainer::platform::open_browser(&url) {
                eprintln!("could not open a browser: {e}");
            }
        }
        // "Quit app" (`POST /api/local/quit`): stop taking connections, let
        // requests in flight finish, but wait no more than QUIT_GRACE for them
        // (an open terminal's socket would hold a graceful shutdown forever).
        let quit = state.quit.clone();
        let (stopping, stopped) = tokio::sync::oneshot::channel::<()>();
        let serve = axum::serve(listener, app(state)).with_graceful_shutdown(async move {
            quit.notified().await;
            println!("Quitting: the page asked the app to stop");
            let _ = stopping.send(());
        });
        tokio::select! {
            served = serve => served?,
            () = async {
                match stopped.await {
                    Ok(()) => tokio::time::sleep(QUIT_GRACE).await,
                    Err(_) => std::future::pending().await,
                }
            } => {}
        }
        println!("Training has stopped");
        anyhow::Ok(())
    });
    // Tasks still running (a sync, a terminal's reader) are dropped here
    // rather than waited for.
    rt.shutdown_timeout(QUIT_GRACE);
    served
}

/// Loads the local app's courses off the async workers and reports what
/// loaded. A load that panics still ends the wait, with the problem shown
/// in the library, so no request is left waiting for it. Returns whether
/// the load finished (a load with problems in some modules still counts).
async fn load_courses(modules: Arc<trainer::web::SharedModules>, modules_dir: PathBuf) -> bool {
    let loading = modules.clone();
    match tokio::task::spawn_blocking(move || loading.load_first()).await {
        Ok(notes) => {
            let set = modules.snapshot();
            for d in &set.load_errors {
                println!("{d}");
            }
            for d in &notes {
                println!("note: {d}");
            }
            println!(
                "loaded {} modules from {} and its downloads ({} problems)",
                set.modules.len(),
                modules_dir.display(),
                set.load_errors.len()
            );
            true
        }
        Err(e) => {
            eprintln!("could not load the courses: {e}");
            modules.swap(
                vec![],
                vec![trainer::diag::Diagnostic {
                    file: modules_dir,
                    line: None,
                    message: format!("the courses could not be loaded: {e}"),
                }],
            );
            false
        }
    }
}

/// How long a quit waits for requests in flight, and then for the tasks
/// they left, before the app exits anyway.
const QUIT_GRACE: std::time::Duration = std::time::Duration::from_secs(3);

/// This app, found answering on `port`.
enum RunningApp {
    /// Its `/healthz` answers 200 as the local role: its address.
    Healthy(String),
    /// Its `/healthz` answers 503 with the app's marker: the reason given.
    Unhealthy(String),
}

/// This app when it is the program answering on `port`: its `/healthz`
/// carries the app's marker, with 200 as the local role (healthy) or 503
/// (unhealthy). Anything else, including no answer within two seconds, is
/// `None`.
async fn running_app(port: u16) -> Option<RunningApp> {
    let url = format!("http://127.0.0.1:{port}/");
    let client = trainer::sync::http::Client::new().with_timeout(std::time::Duration::from_secs(2));
    let (status, body) = client
        .request(hyper::Method::GET, &format!("{url}healthz"), None, None)
        .await
        .ok()?;
    if body.get("app").and_then(|v| v.as_str()) != Some(trainer::web::APP_MARKER) {
        return None;
    }
    if status == hyper::StatusCode::SERVICE_UNAVAILABLE {
        let reason = body
            .get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or("no reason given");
        return Some(RunningApp::Unhealthy(reason.to_string()));
    }
    let is_local = status == hyper::StatusCode::OK
        && body.get("role").and_then(|v| v.as_str()) == Some("local");
    is_local.then_some(RunningApp::Healthy(url))
}

/// Whether the program on `port` is an older copy of this app, from before
/// `/healthz` named it (Phase 12): those answer `/healthz` with the page
/// itself, titled "Training". Reads at most 64 KiB within two seconds.
async fn older_app(port: u16) -> bool {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let probe = async {
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .ok()?;
        let request = format!("GET /healthz HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n\r\n");
        stream.write_all(request.as_bytes()).await.ok()?;
        let mut body = Vec::new();
        stream.take(64 * 1024).read_to_end(&mut body).await.ok()?;
        Some(is_older_app_page(&String::from_utf8_lossy(&body)))
    };
    tokio::time::timeout(std::time::Duration::from_secs(2), probe)
        .await
        .ok()
        .flatten()
        .unwrap_or(false)
}

/// An older app's `/healthz` answer: a 200 carrying the app's page.
fn is_older_app_page(response: &str) -> bool {
    let status_ok = response
        .lines()
        .next()
        .is_some_and(|l| l.starts_with("HTTP/") && l.split_whitespace().nth(1) == Some("200"));
    status_ok && response.contains("<title>Training</title>") && response.contains("/style.css")
}

/// The built-in Python for the local app's check scripts, starting in the
/// background; the console says when it is ready, or why there is none.
#[cfg(all(feature = "local", feature = "sandbox"))]
fn local_sandbox(runtime: Option<PathBuf>, data_dir: &Path) -> trainer::web::LocalSandbox {
    Some(trainer::check::local_exec::BuiltInPython::start(
        runtime,
        data_dir.to_path_buf(),
    ))
}

/// No built-in Python in this build: the local app has no sandbox.
#[cfg(not(all(feature = "local", feature = "sandbox")))]
fn local_sandbox(runtime: Option<PathBuf>, data_dir: &Path) -> trainer::web::LocalSandbox {
    let _ = (runtime, data_dir);
    None
}

fn run_serve(args: trainer::server::ServeArgs) -> anyhow::Result<()> {
    let data_dir = expand_home(
        args.data_dir
            .as_deref()
            .unwrap_or(trainer::server::DEFAULT_DATA_DIR),
    );
    if let Some(username) = &args.create_admin {
        let password = trainer::server::read_new_password(args.password_stdin, username)?;
        let user = trainer::server::create_admin(&data_dir, username, &password)?;
        println!("{}", user.id);
        return Ok(());
    }
    let sandbox = args.sandbox_flags()?;
    let config = trainer::server::ServerConfig::load(&data_dir, args)?;
    trainer::server::run(config, sandbox)
}

#[cfg(test)]
mod older_app_tests {
    use super::is_older_app_page;

    const OLD_PAGE: &str = "HTTP/1.1 200 OK\r\ncontent-type: text/html\r\n\r\n<!doctype html>\n<html lang=\"en-AU\">\n<head>\n  <title>Training</title>\n  <link rel=\"stylesheet\" href=\"/style.css\">";

    #[test]
    fn the_old_apps_page_on_healthz_is_recognised() {
        assert!(is_older_app_page(OLD_PAGE));
    }

    #[test]
    fn another_program_is_not_the_old_app() {
        assert!(!is_older_app_page(
            "HTTP/1.0 404 File not found\r\n\r\n<title>Error response</title>"
        ));
        assert!(!is_older_app_page(
            "HTTP/1.1 200 OK\r\n\r\n<title>Some other site</title>"
        ));
        assert!(!is_older_app_page(
            &OLD_PAGE.replace("200 OK", "404 Not Found")
        ));
        assert!(!is_older_app_page(""));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    fn args(a: &[&str]) -> Vec<OsString> {
        a.iter().map(OsString::from).collect()
    }

    #[test]
    fn no_arguments_runs_local_open() {
        let cli = Cli::try_parse_from(effective_args(args(&["trainer"]))).unwrap();
        match cli.command {
            Command::Local {
                port, open, watch, ..
            } => {
                assert_eq!(port, 4747);
                assert!(open);
                assert!(!watch);
            }
            _ => panic!("not local"),
        }
    }

    #[test]
    fn arguments_are_left_alone() {
        for a in [
            &["trainer", "--help"][..],
            &["trainer", "local"],
            &["trainer", "--version"],
        ] {
            assert_eq!(effective_args(args(a)), args(a));
        }
        let cli = Cli::try_parse_from(effective_args(args(&["trainer", "local"]))).unwrap();
        assert!(matches!(cli.command, Command::Local { open: false, .. }));
        // A stray flag with no subcommand is still a usage error.
        assert!(Cli::try_parse_from(effective_args(args(&["trainer", "--open"]))).is_err());
    }
}
