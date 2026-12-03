//! JSON endpoints under `/api`.

use std::collections::{HashMap, HashSet};
use std::io;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use pulldown_cmark::{html, Event as Md, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use serde_json::{json, Value};

use super::auth::{current_user, server_state};
use super::prefs::{avatars_game, game_off, hide_game, learner_prefs, theme_game};
use super::trust::{refuse_untrusted, Action};
use super::{
    error, resolve_learner, resolve_learner_user, ApiError, ApiJson, AppRole, AppState, ModuleSet,
    OptionalJson,
};
use crate::accounts::files::conflict_name;
use crate::accounts::{unix_seconds, User, UserRole};
use crate::avatars;
use crate::certificate;
use crate::check::answer::{parse_answers_file, ANSWERS_FILE};
use crate::check::choice::letter;
use crate::check::command::run_process;
use crate::check::exec::{Exec, NoExec};
use crate::check::files::safe_join;
use crate::check::tool::{
    cap_output, check_tool_output_as, command_text, direct_timeout_message,
    direct_unreadable_message, shown_command, ToolMode, TOOL_TIMEOUT_SECS,
};
use crate::check::{
    run_button, run_runs_on_server, runs_on_server, AnswerItem, CheckOutcome, CheckSpec, ChoiceItem,
};
use crate::courses::visibility::{self, Viewer};
use crate::eventmode::gate::{self as event_gate, Gate, ModuleView, TableGate};
use crate::eventmode::hints::{self, HintStatus};
use crate::eventmode::EventError;
use crate::game;
use crate::image::{alt_text, escape_html, image_ref, lesson_image, ImageKind, ImageRef};
use crate::module::{
    learner_sections, os_blocks, story_sections, Lesson, Module, RunForm, WorkArea,
};
use crate::process::LOCAL_ONLY;
use crate::progress::{done_keys, Event, EventKind, Learner};
use crate::story::engine::{best_path, detours, replay, ReplayError, StoryState};
use crate::story::{Ending, Story};
use crate::validate::{refused_link_scheme, removed_list, run_in_with, with_context_exec};
use crate::work_store::{copy_digest, may_store, Saved, Seen, WorkError, ANSWER_FILE};

type ApiResult = Result<Response, ApiError>;

/// The learner routes; in the server role they sit behind a session. The
/// server has no `POST /api/learner`: its learners are accounts, and `GET`
/// answers the signed-in user.
pub fn routes(role: AppRole) -> Router<AppState> {
    let learner = match role {
        AppRole::Local => get(get_learner).post(create_learner),
        AppRole::Server => get(get_learner),
    };
    let router = Router::new()
        .route("/api/learner", learner)
        .route("/api/modules", get(list_modules))
        .route("/api/modules/{id}", get(module_detail))
        .route("/api/lessons/{id}/{key}", get(lesson))
        .route(
            "/api/lessons/{id}/{key}/files/{*name}",
            get(read_file).put(write_file).delete(dismiss_file),
        )
        .route("/api/lessons/{id}/{key}/check", post(check))
        .route(
            "/api/lessons/{id}/{key}/answers",
            get(read_answers).put(write_answers),
        )
        .route("/api/lessons/{id}/{key}/hint", post(hint))
        .route("/api/lessons/{id}/{key}/story", post(story))
        .route("/api/progress", get(progress))
        .route("/api/certificate/{id}", get(certificate))
        .route("/api/lessons/{id}/{key}/reset", post(reset))
        .route("/api/lessons/{id}/{key}/run", post(run))
        .route("/api/lessons/{id}/{key}/solution", post(solution))
        .route("/api/lessons/{id}/{key}/preview-check", post(preview_check))
        .merge(super::prefs::routes());
    match role {
        // The direct run of a setup lesson's tool runs a program on this
        // computer: the local app's alone (404 on the server).
        AppRole::Local => router.route("/api/lessons/{id}/{key}/tool", post(tool)),
        AppRole::Server => router,
    }
}

/// Lesson images need no session: the module texts are not secret.
pub fn public_routes() -> Router<AppState> {
    Router::new().route("/module-assets/{id}/{file}", get(module_asset))
}

/// 404 for any module asset that isn't served, whatever the reason.
pub(super) fn no_asset() -> Response {
    error(StatusCode::NOT_FOUND, "no such module asset").into_response()
}

/// A lesson image from the module's `assets/` (design §3.10): only a PNG,
/// WebP or JPEG of at most 1 MB whose bytes match its name, inside the
/// folder, served with the type its bytes prove. Public for a course
/// visible to all; for any other, the request's own session must be able
/// to see it ([`visibility`]), or it answers as a missing asset.
async fn module_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, file)): Path<(String, String)>,
) -> Response {
    if !Viewer::load(&state, None).sees(&id) {
        // No session layer here: the cookie is read only for such a course.
        // A session that can't be read is no session (fail closed).
        let user = current_user(&state, &headers).ok().flatten();
        if !visibility::can_see(&state, user.as_ref(), &id) {
            return no_asset();
        }
    }
    let set = state.modules.snapshot();
    let Some(m) = set.modules.iter().find(|m| m.id == id) else {
        return no_asset();
    };
    let Ok((path, kind)) = lesson_image(&m.root, &file) else {
        return no_asset();
    };
    match std::fs::read(path) {
        // Re-sniff what was read: the file may have changed since the check.
        Ok(bytes) if ImageKind::sniff(&bytes) == Some(kind) => (
            [
                (header::CONTENT_TYPE, kind.mime()),
                (header::CACHE_CONTROL, "no-cache"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        _ => no_asset(),
    }
}

pub(super) fn internal(e: impl std::fmt::Display) -> ApiError {
    error(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

pub(super) fn io_error(e: io::Error) -> ApiError {
    match e.kind() {
        io::ErrorKind::NotFound => error(StatusCode::NOT_FOUND, e.to_string()),
        io::ErrorKind::InvalidInput => error(StatusCode::BAD_REQUEST, e.to_string()),
        _ => internal(e),
    }
}

fn work_error(e: WorkError) -> ApiError {
    match e {
        WorkError::NotEditable(_) => error(StatusCode::FORBIDDEN, e.to_string()),
        WorkError::NotFound(_) => error(StatusCode::NOT_FOUND, e.to_string()),
        WorkError::TooLarge(_) => error(StatusCode::PAYLOAD_TOO_LARGE, e.to_string()),
        WorkError::BadAnswers(_) => error(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        WorkError::BadClock => error(StatusCode::BAD_REQUEST, e.to_string()),
        // The page keeps the typing and names the copy that waits.
        WorkError::UnresolvedConflict(ref name) => {
            let copy = crate::accounts::files::conflict_name(name);
            error(StatusCode::CONFLICT, e.to_string()).with("unresolved_conflict", json!(copy))
        }
        // A Dismiss or Use it of a copy that changed since it was shown.
        WorkError::CopyChanged(ref copy) => {
            let copy = copy.clone();
            error(StatusCode::CONFLICT, e.to_string()).with("copy_changed", json!(copy))
        }
        WorkError::Io(e) => io_error(e),
        WorkError::Db(e) => internal(e),
    }
}

/// A save's answer for the page: the `seq` the name now holds (null on
/// disk) and, after a conflict, the name the other version was kept as.
fn saved_json(saved: &Saved) -> Value {
    json!({"ok": true, "seq": saved.seq, "conflict": saved.conflict})
}

/// 409 "Do this in the local app": the lesson needs the learner's computer.
pub(super) fn local_only() -> ApiError {
    error(StatusCode::CONFLICT, LOCAL_ONLY)
}

/// Whether the lesson can be done here; the error is the reason shown on
/// its card. Everything runs in the local role. On the server each lesson
/// decides by its work area, check and Run, and whether this server has a
/// sandbox, whatever its module's `requires` (`check::runs_on_server`).
fn runs_here(state: &AppState, l: &Lesson) -> Result<(), &'static str> {
    if state.is_server() {
        runs_on_server(l, has_sandbox(state))
    } else {
        Ok(())
    }
}

/// Whether the lesson's Run button works here: any Run in the local role;
/// on the server, a `[run] python` or `[run] sql` of a lesson that runs
/// there, in its sandbox (`check::run_runs_on_server`).
fn run_here(state: &AppState, l: &Lesson) -> bool {
    if state.is_server() {
        run_runs_on_server(l, has_sandbox(state)).is_ok()
    } else {
        l.run.is_some()
    }
}

/// How many of a module's lessons can't be done here: none in the local
/// role.
fn local_lessons(state: &AppState, m: &Module) -> usize {
    m.lessons().filter(|l| runs_here(state, l).is_err()).count()
}

/// Whether a module card can be started here: at least one of its lessons
/// can be done here (any non-empty module, in the local role).
fn module_runs_here(state: &AppState, m: &Module) -> bool {
    !state.is_server() || m.lessons().any(|l| runs_here(state, l).is_ok())
}

/// Every acting route on a lesson calls this first: 409 when the lesson
/// can't be done in this role.
fn refuse_unless_runs_here(state: &AppState, t: &Target) -> Result<(), ApiError> {
    runs_here(state, t.lesson()).map_err(|_| local_only())
}

/// What runs `user`'s code on the server: the sandbox, given the
/// learner's `files` and the lesson's own, under `user`'s quota, when this
/// server has one; otherwise nothing ([`NoExec`] refuses). Never the local
/// app's `NativeExec`, even in a build that has it.
fn server_exec(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    files: Vec<(String, Vec<u8>)>,
    user: &str,
    kind: &'static str,
) -> Result<RoleExec, String> {
    #[cfg(feature = "sandbox")]
    if let (Some(sandbox), Some(server)) = (&state.sandbox, &state.server) {
        let inputs = crate::sandbox::LessonInputs::new(m, l, files)?;
        // Logged when the executor is dropped, inside the blocking work,
        // so a run whose client went away (or whose check panicked) still
        // gets its one line.
        let (log, who, lesson) = (server.clone(), user.to_string(), m.lesson_id(l));
        let done: crate::sandbox::OnDone = Box::new(move |outcome, took, waited| {
            log.run_log.record(
                &log.log,
                log.clock.now(),
                &who,
                &lesson,
                kind,
                took,
                waited,
                outcome.as_str(),
                outcome.is_refusal(),
            );
        });
        let exec = crate::sandbox::SandboxExec::new(sandbox.clone(), inputs)
            .for_user(user, server.clock.clone())
            .on_done(done);
        return Ok(RoleExec::Sandbox(Box::new(exec)));
    }
    let _ = (state, m, l, files, user, kind);
    Ok(RoleExec::Server(Box::new(NoExec)))
}

/// Refuses `user`'s check or Run of `l` up front, before its module files
/// or stored work are read, when the sandbox would refuse it for the
/// user's quota anyway (a run still going, or an empty bucket); logged as
/// the executor would log it. Only on a server with a sandbox, and only for
/// a request that runs code there (`runs_code`): answers and file checks
/// never touch the quota. The executor's own admission still decides.
fn refuse_over_quota(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    user: &str,
    kind: &'static str,
    runs_code: bool,
) -> Result<(), ApiError> {
    #[cfg(feature = "sandbox")]
    if let (Some(sandbox), Some(server), true) = (&state.sandbox, &state.server, runs_code) {
        let Some(q) = sandbox.quotas().would_refuse(user, server.clock.now()) else {
            return Ok(());
        };
        let outcome = match q {
            crate::sandbox::QuotaRefusal::StillGoing => crate::sandbox::RunOutcome::InFlight,
            crate::sandbox::QuotaRefusal::TooMany { .. } => crate::sandbox::RunOutcome::Quota,
        };
        let zero = std::time::Duration::ZERO;
        server.run_log.record(
            &server.log,
            server.clock.now(),
            user,
            &m.lesson_id(l),
            kind,
            zero,
            zero,
            outcome.as_str(),
            true,
        );
        return Err(refusal_error(&crate::sandbox::Refusal::Quota(q)));
    }
    let _ = (state, m, l, user, kind, runs_code);
    Ok(())
}

/// The 429 (quota) or 503 (every slot busy) for a sandbox refusal.
#[cfg(feature = "sandbox")]
fn refusal_error(r: &crate::sandbox::Refusal) -> ApiError {
    let status = match r {
        crate::sandbox::Refusal::Busy => StatusCode::SERVICE_UNAVAILABLE,
        crate::sandbox::Refusal::Quota(_) => StatusCode::TOO_MANY_REQUESTS,
    };
    let secs = crate::sandbox::whole_secs(r.retry_after());
    error(status, r.message()).retry_after(secs)
}

/// The executor a check or Run gets in this role; the only place the web
/// layer picks one. The local app gets [`local_exec`]: `LocalExec` in a
/// build with both features (`python` check scripts in the sandbox, the
/// rest native), else this build's default. The server gets
/// [`server_exec`] when it has the learner's `files` to run, and [`NoExec`]
/// otherwise (an answer check, which runs nothing): never the local app's
/// executor, even in a build that has it.
enum RoleExec {
    #[cfg(not(all(feature = "local", feature = "sandbox")))]
    Local(&'static dyn Exec),
    #[cfg(all(feature = "local", feature = "sandbox"))]
    LocalExec(Box<crate::check::local_exec::LocalExec>),
    Server(Box<dyn Exec>),
    #[cfg(feature = "sandbox")]
    Sandbox(Box<crate::sandbox::SandboxExec>),
}

impl RoleExec {
    fn get(&self) -> &dyn Exec {
        match self {
            #[cfg(not(all(feature = "local", feature = "sandbox")))]
            RoleExec::Local(e) => *e,
            #[cfg(all(feature = "local", feature = "sandbox"))]
            RoleExec::LocalExec(e) => e.as_ref(),
            RoleExec::Server(e) => e.as_ref(),
            #[cfg(feature = "sandbox")]
            RoleExec::Sandbox(e) => e.as_ref(),
        }
    }

    /// Whether a run couldn't be set up: the server's fault, not the
    /// learner's (M7), so the attempt never counts as a wrong answer.
    fn fault(&self) -> bool {
        #[cfg(all(feature = "local", feature = "sandbox"))]
        if let RoleExec::LocalExec(e) = self {
            return e.fault();
        }
        #[cfg(feature = "sandbox")]
        if let RoleExec::Sandbox(e) = self {
            return e.outcome() == Some(crate::sandbox::RunOutcome::Error);
        }
        false
    }

    /// The 429 or 503 to answer with when the sandbox refused this
    /// request; `None` when it ran, or tried nothing there.
    fn refusal(&self) -> Option<ApiError> {
        #[cfg(feature = "sandbox")]
        if let RoleExec::Sandbox(e) = self {
            return e.refusal().map(|r| refusal_error(&r));
        }
        None
    }
}

/// The executor for `user`'s check or Run of `l`.
fn role_exec(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    files: Option<Vec<(String, Vec<u8>)>>,
    user: &str,
    kind: &'static str,
) -> Result<RoleExec, String> {
    if !state.is_server() {
        return local_exec(state, m, l, user, kind);
    }
    match files {
        Some(files) => server_exec(state, m, l, files, user, kind),
        None => Ok(RoleExec::Server(Box::new(NoExec))),
    }
}

/// The local app's executor for `user`'s check or Run of `l`. With both
/// features, `LocalExec`: a check with a check script gets the built-in
/// Python's sandbox (waiting for it while it starts), given the working
/// copy's editable files (as the server stores them; locally everyone acts
/// as themselves) and the lesson's own. Otherwise this build's default.
fn local_exec(
    state: &AppState,
    m: &Module,
    l: &Lesson,
    user: &str,
    kind: &'static str,
) -> Result<RoleExec, String> {
    #[cfg(all(feature = "local", feature = "sandbox"))]
    {
        use crate::check::local_exec::LocalExec;
        let exec = if kind == "check" {
            LocalExec::for_check(state.python.as_deref(), m, l, || {
                state
                    .work
                    .work_files(user, m, l)
                    .map_err(|e| format!("the working files can't be read: {e}"))
            })?
        } else {
            LocalExec::native_only()
        };
        Ok(RoleExec::LocalExec(Box::new(exec)))
    }
    #[cfg(not(all(feature = "local", feature = "sandbox")))]
    {
        let _ = (state, m, l, user, kind);
        Ok(RoleExec::Local(crate::check::exec::default_exec()))
    }
}

/// Whether this server can run learner code.
pub(crate) fn has_sandbox(state: &AppState) -> bool {
    #[cfg(feature = "sandbox")]
    {
        state.sandbox.is_some()
    }
    #[cfg(not(feature = "sandbox"))]
    {
        let _ = state;
        false
    }
}

pub(super) fn learner(state: &AppState, headers: &HeaderMap) -> Result<Learner, ApiError> {
    resolve_learner(state, headers)
        .map_err(internal)?
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "no learner"))
}

/// An [`EventError`] as its status, with each problem listed under
/// `errors` when there are several.
pub(super) fn event_error(e: EventError) -> ApiError {
    match e {
        EventError::Db(e) => internal(e),
        EventError::Invalid(errs) => {
            error(StatusCode::BAD_REQUEST, errs.join("; ")).with("errors", json!(errs))
        }
        e => {
            let status =
                StatusCode::from_u16(e.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
            error(status, e.to_string())
        }
    }
}

/// The event gate for `who` on `t` (Plan 2d, P1), called by every lesson
/// handler once `Target::find` has the lesson: who the request acts as
/// (`who`, or their table), or the event's refusal. The local app has no
/// events: everyone acts as themselves.
fn gate(
    state: &AppState,
    who: &Learner,
    t: &Target,
    a: event_gate::Action,
) -> Result<Gate, ApiError> {
    match server_state(state) {
        Some(server) => event_gate::gate(&server.events, &who.id, t.module(), t.lesson(), a)
            .map_err(event_error),
        None => Ok(Gate::own(&who.id)),
    }
}

/// The lesson GET's gate ([`event_gate::lesson_gate`]): who `who` acts
/// as, and why a member's lesson shows as a locked card, if it does.
fn lesson_gate(
    state: &AppState,
    who: &Learner,
    t: &Target,
) -> Result<(Gate, Option<&'static str>), ApiError> {
    match server_state(state) {
        Some(server) => event_gate::lesson_gate(&server.events, &who.id, t.module(), t.lesson())
            .map_err(event_error),
        None => Ok((Gate::own(&who.id), None)),
    }
}

/// Every progress event of a table, read by its exact learner id, never
/// through an identity set (P3).
fn table_events(state: &AppState, team: &TableGate) -> Result<Vec<Event>, ApiError> {
    team_events(state, &team.team.learner_id)
}

/// [`table_events`] by the table's `team:` learner id.
fn team_events(state: &AppState, team: &str) -> Result<Vec<Event>, ApiError> {
    // Read per row: one row this version can't read never blocks a hint,
    // a check or a page (the scorer reads the same way).
    let ids = [team.to_string()];
    let (events, _) = state.store.readable_events(&ids).map_err(internal)?;
    Ok(events.into_iter().map(|(_, e)| e).collect())
}

/// A table's hint on `t`'s lesson, from its `events`: its counted wrong
/// answers there so far, and the lesson's scoring window.
fn table_hint(
    state: &AppState,
    team: &TableGate,
    t: &Target,
    events: &[Event],
) -> Result<(usize, hints::Window), ApiError> {
    let server = server_state(state).ok_or_else(|| internal("an event off the server"))?;
    let window =
        event_gate::lesson_window(&server.events, team, &t.lesson().key).map_err(event_error)?;
    let lesson_id = t.module().lesson_id(t.lesson());
    let wrong = hints::wrong_answers(events, &lesson_id, window, &state.device_id);
    Ok((wrong, window))
}

/// How `m` shows to `who` ([`event_gate::module_view`]); the local app
/// has no events.
pub(super) fn module_view(
    state: &AppState,
    who: &Learner,
    m: &Module,
) -> Result<ModuleView, EventError> {
    match server_state(state) {
        Some(server) => event_gate::module_view(&server.events, &who.id, m),
        None => Ok(ModuleView::Own),
    }
}

/// What this request's user may see ([`visibility`]): the signed-in user
/// in the server role; everything in the local app.
pub(super) fn viewer(state: &AppState, headers: &HeaderMap) -> Result<Viewer, ApiError> {
    let user = current_user(state, headers).map_err(internal)?;
    Ok(Viewer::load(state, user.as_ref()))
}

/// The histories one request has read, by acting learner id: each is
/// read once however many modules ask for it (R6). Per request only,
/// never shared between requests or users.
#[derive(Default)]
struct Histories {
    by_id: HashMap<String, Vec<Event>>,
}

impl Histories {
    /// `id`'s history ([`ProgressStore::events_for`], its identity set),
    /// read on first use.
    ///
    /// [`ProgressStore::events_for`]: crate::progress::ProgressStore::events_for
    fn of(&mut self, state: &AppState, id: &str) -> Result<&[Event], ApiError> {
        if !self.by_id.contains_key(id) {
            let events = state.store.events_for(id).map_err(internal)?;
            self.by_id.insert(id.to_string(), events);
        }
        Ok(&self.by_id[id])
    }

    /// A table's history ([`team_events`]: its exact `team:` id, per
    /// row), read on first use. A `team:` id is never a person's, so the
    /// two kinds of key can't meet.
    fn of_table(&mut self, state: &AppState, team: &str) -> Result<&[Event], ApiError> {
        if !self.by_id.contains_key(team) {
            let events = team_events(state, team)?;
            self.by_id.insert(team.to_string(), events);
        }
        Ok(&self.by_id[team])
    }
}

/// Runs `f`, a handler's database work, on the blocking pool, so a long
/// history read never holds an async worker.
pub(super) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(f).await.map_err(join_error)?
}

/// The answer when a blocking task panicked or was cancelled: a fixed
/// 500. The panic text is logged here, never sent to the client.
pub(super) fn join_error(e: tokio::task::JoinError) -> ApiError {
    use std::io::Write;
    // Never panics, as the server's log sink.
    let _ = writeln!(std::io::stderr(), "trainer: a request's task failed: {e}");
    error(StatusCode::INTERNAL_SERVER_ERROR, INTERNAL_FAILURE)
}

/// [`join_error`]'s message.
pub(super) const INTERNAL_FAILURE: &str = "Something went wrong on the server";

/// A lesson located by index so it can move into blocking tasks without cloning.
#[derive(Clone)]
pub(super) struct Target {
    set: Arc<ModuleSet>,
    mi: usize,
    ci: usize,
    li: usize,
}

impl Target {
    /// The lesson `key` of module `id`. A course this request's user can't
    /// see ([`visibility`]) answers exactly as an unknown id.
    pub(super) fn find(
        state: &AppState,
        headers: &HeaderMap,
        id: &str,
        key: &str,
    ) -> Result<Self, ApiError> {
        let set = state.modules.snapshot();
        let viewer = viewer(state, headers)?;
        let mi = set
            .modules
            .iter()
            .position(|m| m.id == id && viewer.sees(&m.id))
            .ok_or_else(|| error(StatusCode::NOT_FOUND, format!("no module {id:?}")))?;
        let m = &set.modules[mi];
        for (ci, c) in m.chapters.iter().enumerate() {
            if let Some(li) = c.lessons.iter().position(|l| l.key == key) {
                return Ok(Target {
                    set: set.clone(),
                    mi,
                    ci,
                    li,
                });
            }
        }
        Err(error(
            StatusCode::NOT_FOUND,
            format!("no lesson {key:?} in {id:?}"),
        ))
    }

    pub(super) fn module(&self) -> &Module {
        &self.set.modules[self.mi]
    }

    pub(super) fn lesson(&self) -> &Lesson {
        &self.set.modules[self.mi].chapters[self.ci].lessons[self.li]
    }
}

async fn get_learner(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    match resolve_learner(&state, &headers).map_err(internal)? {
        Some(l) => Ok(Json(l).into_response()),
        // Server: no session. Local: the first run.
        None if state.is_server() => Err(error(StatusCode::UNAUTHORIZED, "Sign in first")),
        None => Err(error(StatusCode::NOT_FOUND, "no learner")),
    }
}

#[derive(Deserialize)]
struct NewLearner {
    name: String,
}

/// Adds a profile (local role, design §3.11) and switches this browser to
/// it. The first is the learner of a fresh install; a later one is another
/// person's profile on the same computer, with its own progress.
async fn create_learner(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<NewLearner>,
) -> ApiResult {
    let name = body.name.trim().to_string();
    if name.is_empty() {
        return Err(error(StatusCode::BAD_REQUEST, "name must not be empty"));
    }
    let l = state.store.create_learner(&name).map_err(internal)?;
    let mut res = Json(&l).into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        super::sync_client::profile_cookie(&l.id)?,
    );
    Ok(res)
}

/// The library: the courses this person can see ([`visibility`]). For a
/// member of a live event, the event's module counts its scope and their
/// table's progress; a live event that doesn't read shows none of
/// anyone's progress on its module.
async fn list_modules(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let (st, h) = (state.clone(), headers.clone());
    let mut out = blocking(move || library(&st, &h)).await?;
    out.extend(remote_modules(&state, &headers).await?);
    Ok(Json(out).into_response())
}

/// [`list_modules`]'s own courses, off the async workers: each acting
/// identity's history is read once ([`Histories`]).
fn library(state: &AppState, headers: &HeaderMap) -> Result<Vec<Value>, ApiError> {
    let set = state.modules.snapshot();
    let who = resolve_learner(state, headers).map_err(internal)?;
    let viewer = viewer(state, headers)?;
    let mut histories = Histories::default();
    let mut out = Vec::new();
    for m in set.modules.iter().filter(|m| viewer.sees(&m.id)) {
        let mut event_view = false;
        let (total, done) = match &who {
            None => (m.lessons().count(), HashSet::new()),
            Some(who) => match module_view(state, who, m) {
                Ok(ModuleView::Own) => (
                    m.lessons().count(),
                    done_keys(histories.of(state, &who.id)?, m),
                ),
                Ok(ModuleView::Event(v)) => {
                    event_view = true;
                    // The table, by its exact id and per row, as its
                    // lesson page reads it (P3).
                    let done = match v.learner_id() {
                        Some(team) => done_keys(histories.of_table(state, team)?, m),
                        None => HashSet::new(),
                    };
                    let in_scope = |k: &String| v.in_scope(k);
                    let total = m.lessons().filter(|l| v.in_scope(&l.key)).count();
                    (total, done.into_iter().filter(in_scope).collect())
                }
                Err(EventError::Unreadable(_)) => {
                    event_view = true;
                    (m.lessons().count(), HashSet::new())
                }
                Err(e) => return Err(event_error(e)),
            },
        };
        let mut row = json!({
            "id": m.id,
            "title": m.title,
            "kind": m.kind,
            "summary": m.summary,
            "requires": m.requires,
            "glyph": m.glyph,
            "accent": m.accent,
            "total": total,
            "done": done.len(),
            "runs_here": module_runs_here(state, m),
            "local_lessons": local_lessons(state, m),
            "version": m.version,
        });
        // What the phone can open now, on a learner's own view only.
        if let (Some(who), false) = (&who, event_view) {
            let w = phone_window_of(state, histories.of(state, &who.id)?, m);
            row["phone_ready"] = json!(w.online_open.len());
        }
        out.push(row);
    }
    Ok(out)
}

/// The phone window of `m` for `learner_id`: what a passed lesson at any
/// revision has opened (PWA design section 3.3).
pub(super) fn phone_window_of(
    state: &AppState,
    events: &[Event],
    m: &Module,
) -> crate::offline::PhoneWindow {
    let passed = crate::progress::passed_keys(events, m);
    crate::offline::phone_window(m, &passed, has_sandbox(state))
}

/// The local app's offer of the paired server's modules not on this
/// computer, each `{remote: true}` with its version and download size.
/// None while the server can't be reached (the offline screen shows only
/// what is here), when unpaired, and on the server.
async fn remote_modules(state: &AppState, headers: &HeaderMap) -> Result<Vec<Value>, ApiError> {
    let (Some(client), Some(who)) = (
        state.sync.as_ref(),
        resolve_learner(state, headers).map_err(internal)?,
    ) else {
        return Ok(vec![]);
    };
    let status = client.status(&who.id).await.map_err(internal)?;
    if matches!(status["state"].as_str(), Some("unpaired" | "offline")) {
        return Ok(vec![]);
    }
    Ok(client
        .offered(&who.id)
        .into_iter()
        .map(|r| {
            json!({
                "id": r.id,
                "version": r.version,
                "title": r.title,
                "summary": r.summary,
                "requires": r.requires,
                "glyph": r.glyph,
                "accent": r.accent,
                "size": r.size,
                "remote": true,
            })
        })
        .collect())
}

/// Modules that failed to load: admin only in the server role (mounted
/// from `roles::admin_handlers`).
pub(super) async fn load_errors(State(state): State<AppState>) -> Json<Vec<String>> {
    Json(
        state
            .modules
            .snapshot()
            .load_errors
            .iter()
            .map(|d| d.to_string())
            .collect(),
    )
}

async fn module_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    let set = state.modules.snapshot();
    // A course this person can't see answers as an unknown id.
    let viewer = viewer(&state, &headers)?;
    let m = set
        .modules
        .iter()
        .find(|m| m.id == id && viewer.sees(&m.id))
        .ok_or_else(|| error(StatusCode::NOT_FOUND, format!("no module {id:?}")))?;
    let who = resolve_learner(&state, &headers).map_err(internal)?;
    let view = match &who {
        Some(who) => module_view(&state, who, m).map_err(event_error)?,
        None => ModuleView::Own,
    };
    // A member sees the event's lessons only, with their table's progress
    // (none before they are seated); gated ones are `locked` until the
    // reveal, and each chapter says its `part` in the event.
    // On their own view, whether they have earned its certificate: the
    // course page's banner (Certificates_Design section 5).
    let mut earned = false;
    let (done, event) = match (&view, &who) {
        (ModuleView::Own, Some(who)) => {
            let events = state.store.events_for(&who.id).map_err(internal)?;
            earned = certificate::completed_at(&events, m).is_some();
            (done_keys(&events, m), None)
        }
        (ModuleView::Own, None) => (HashSet::new(), None),
        (ModuleView::Event(v), _) => match v.learner_id() {
            // By its exact id and per row, as the lesson page (P3).
            Some(team) => (done_keys(&team_events(&state, team)?, m), Some(v)),
            None => (HashSet::new(), Some(v)),
        },
    };
    let chapters: Vec<Value> = m
        .chapters
        .iter()
        .filter_map(|c| {
            let lessons: Vec<Value> = c
                .lessons
                .iter()
                .filter(|l| event.is_none_or(|v| v.in_scope(&l.key)))
                .map(|l| {
                    let mut row = json!({
                        "key": l.key,
                        "title": l.title,
                        "done": done.contains(&l.key),
                        "project": l.project,
                        "runs_here": runs_here(&state, l).is_ok(),
                    });
                    if let Some(v) = event {
                        row["locked"] = json!(v.card(&l.key).is_some());
                    }
                    row
                })
                .collect();
            if event.is_some() && lessons.is_empty() {
                return None;
            }
            let mut chapter = json!({"title": c.title, "lessons": lessons});
            // In an event, what the chapter is to it: played, opened at the
            // reveal, or only the brief the played lessons build on.
            if let Some(v) = event {
                let s = &v.event.settings;
                chapter["part"] = json!(if s.gated_chapters.contains(&c.dir) {
                    "gated"
                } else if s.play_chapters.contains(&c.dir) {
                    "play"
                } else {
                    "brief"
                });
            }
            Some(chapter)
        })
        .collect();
    let cert = earned.then(|| json!({"phrase": certificate::phrase(m)}));
    let mut body = json!({
        "id": m.id,
        "title": m.title,
        "runs_here": module_runs_here(&state, m),
        "local_lessons": local_lessons(&state, m),
        "chapters": chapters,
        "certificate": cert,
    });
    // The phone window, on a learner's own view of the course only.
    if let (ModuleView::Own, Some(who)) = (&view, &who) {
        let events = state.store.events_for(&who.id).map_err(internal)?;
        body["phone"] = json!(phone_window_of(&state, &events, m));
    }
    Ok(Json(body).into_response())
}

/// Lesson markdown to HTML. Modules are not fully trusted: raw HTML is shown
/// as text, never run same-origin. An image becomes an `<img>` only when it
/// points into the module's `assets/` (served by `/module-assets/`); any other
/// image shows its alt text as plain text. A link whose scheme isn't
/// `https:`, `http:`, `mailto:` or none (relative) shows only its text, in
/// every module ([`refused_link_scheme`]; validation refuses them too).
/// Each OS block (`<!-- os: windows -->` … `<!-- /os -->`, design section
/// 3.4) becomes `<div data-os="windows">…</div>`, rendered on its own; the
/// page shows the one for the learner's practice OS.
pub(crate) fn render(md: &str, module_id: &str) -> String {
    let mut out = String::new();
    for (os, text) in os_blocks(md).segments {
        let Some(os) = os else {
            html::push_html(&mut out, render_events(&text, Some(module_id)).into_iter());
            continue;
        };
        out.push_str(&format!("<div data-os=\"{}\">\n", escape_html(&os)));
        html::push_html(&mut out, render_events(&text, Some(module_id)).into_iter());
        out.push_str("</div>\n");
    }
    out
}

/// One heading of a document rendered by [`render_with_toc`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct TocEntry {
    pub id: String,
    pub title: String,
    pub level: u8,
}

/// [`render`], with an `id` on every heading and the headings listed in
/// order, for a reference document's table of contents (Plan 2e, E27).
/// Ids are GitHub's (lower case; letters, digits, `-` and `_` kept,
/// spaces as `-`, a repeat suffixed `-1`, `-2`…), so a Contents list of
/// `#…` links works on GitHub and in the app alike. Lessons keep no ids.
/// A reference document has no `assets/` to serve, so an image shows as
/// its alt text, as a broken lesson image does.
pub(crate) fn render_with_toc(md: &str) -> (String, Vec<TocEntry>) {
    let mut events = render_events(md, None);
    let mut toc = Vec::new();
    let mut used = HashSet::new();
    for i in 0..events.len() {
        let Md::Start(Tag::Heading { level, .. }) = &events[i] else {
            continue;
        };
        let level = *level as u8;
        let mut title = String::new();
        for e in &events[i + 1..] {
            match e {
                Md::End(TagEnd::Heading(_)) => break,
                Md::Text(t) | Md::Code(t) => title.push_str(t),
                _ => {}
            }
        }
        let base: String = title
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let base = if base.is_empty() {
            "section".to_string()
        } else {
            base
        };
        let mut id = base.clone();
        let mut n = 0;
        while !used.insert(id.clone()) {
            n += 1;
            id = format!("{base}-{n}");
        }
        if let Md::Start(Tag::Heading { id: slot, .. }) = &mut events[i] {
            *slot = Some(id.clone().into());
        }
        toc.push(TocEntry { id, title, level });
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    (out, toc)
}

/// The events [`render`] writes out. With no `module_id`, every image is
/// its alt text.
fn render_events<'a>(md: &'a str, module_id: Option<&str>) -> Vec<Md<'a>> {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(md, opts).map(|e| match e {
        Md::Html(s) | Md::InlineHtml(s) => Md::Text(s),
        e => e,
    });
    let mut out_events = Vec::new();
    // For each open link, whether it was dropped (its end goes too).
    let mut links: Vec<bool> = Vec::new();
    while let Some(e) = events.next() {
        let e = match e {
            Md::Start(Tag::Link { ref dest_url, .. }) => {
                let refused = refused_link_scheme(dest_url).is_some();
                links.push(refused);
                if refused {
                    continue;
                }
                e
            }
            Md::End(TagEnd::Link) => {
                if links.pop().unwrap_or(false) {
                    continue;
                }
                e
            }
            e => e,
        };
        let Md::Start(Tag::Image { dest_url, .. }) = e else {
            out_events.push(e);
            continue;
        };
        let alt = alt_text(&mut events).text;
        out_events.push(match (image_ref(&dest_url), module_id) {
            (ImageRef::Asset(file), Some(module_id))
                if ImageKind::from_file_name(file).is_some() =>
            {
                Md::Html(
                    format!(
                        "<img src=\"/module-assets/{}/{}\" alt=\"{}\" loading=\"lazy\">",
                        escape_html(module_id),
                        escape_html(file),
                        escape_html(&alt)
                    )
                    .into(),
                )
            }
            _ => Md::Text(alt.into()),
        });
    }
    out_events
}

async fn lesson(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    blocking(move || lesson_body(state, headers, id, key)).await
}

/// [`lesson`], off the async workers: one history read, the acting
/// learner's. On the server, a person's own lesson also leaves a
/// `lesson_opens` row ([`record_open`]).
fn lesson_body(state: AppState, headers: HeaderMap, id: String, key: String) -> ApiResult {
    let t = Target::find(&state, &headers, &id, &key)?;
    let (m, l) = (t.module(), t.lesson());
    // The user too (server role), for `record_open`'s role test: the same
    // single accounts read `resolve_learner` makes.
    let (who, user) = resolve_learner_user(&state, &headers).map_err(internal)?;
    let g = match &who {
        Some(who) => match lesson_gate(&state, who, &t)? {
            // A member's lesson before its time: the card, nothing of the
            // lesson but its title (no body, hint, draft or `runs_here`).
            (_, Some(reason)) => {
                return Ok(Json(json!({
                    "key": l.key,
                    "title": l.title,
                    "locked": true,
                    "reason": reason,
                }))
                .into_response())
            }
            (g, None) => Some(g),
        },
        None => None,
    };
    // Progress and work are the acting learner's: a member's table.
    let acting = g.as_ref().map(Gate::learner_id);
    // One read: a table's events by its exact id (P3), otherwise the
    // learner's identity set.
    let events = match (&g, acting) {
        (Some(Gate::Event(team)), Some(_)) => table_events(&state, team)?,
        (_, Some(id)) => state.store.events_for(id).map_err(internal)?,
        (_, None) => vec![],
    };
    let done = done_keys(&events, m);
    // A member is shown only the event's lessons (P32).
    let view = g.as_ref().and_then(Gate::view);
    let shown_here = |k: &str| view.is_none_or(|v| v.in_scope(k));
    // Learners never see `## Check`; the hint sits behind a button (design §3.7).
    let (shown, hint) = learner_sections(&l.body_md);
    let builds_on: Vec<Value> = l
        .builds_on
        .iter()
        .filter(|k| shown_here(k))
        .filter_map(|k| m.lesson(k))
        .map(|b| json!({"key": b.key, "title": b.title}))
        .collect();
    let c = &m.chapters[t.ci];
    let strip: Vec<Value> = c
        .lessons
        .iter()
        .filter(|x| shown_here(&x.key))
        .map(|x| json!({"key": x.key, "done": done.contains(&x.key), "project": x.project}))
        .collect();
    // Goal names, so the goals card lists them before the first Check, and
    // which of them are stretch goals.
    let (goals, stretch): (Vec<&str>, Vec<bool>) = match &l.check {
        CheckSpec::Criteria { items } => {
            items.iter().map(|i| (i.name.as_str(), i.optional)).unzip()
        }
        // `answers` boxes and `choice` questions.
        check => check
            .answer_labels()
            .unwrap_or_default()
            .into_iter()
            .unzip(),
    };
    // Typed boxes: an `answers` lesson only (a choice lesson has
    // `choice_items` instead).
    let answer_boxes: Vec<Value> = answer_items(l)
        .unwrap_or_default()
        .iter()
        .map(|i| json!({"label": i.label, "optional": i.optional}))
        .collect();
    let local_reason = runs_here(&state, l).err();
    let conflicts = match acting {
        Some(id) if local_reason.is_none() => state.work.conflicts(id, m, l).map_err(work_error)?,
        _ => vec![],
    };
    // The game layer is the person's own preference (P33).
    let xp = match &who {
        Some(who) if game_off(&state, who)? => Value::Null,
        _ => json!(game::potential_xp(m, l, &events)),
    };
    // A story lesson's brief and final question come on their own; its
    // scenes only through the story route, one at a time (D13).
    let story = (l.work_area == WorkArea::Story).then(|| story_sections(&shown));
    let html = story.as_ref().map_or(shown.as_str(), |s| s.rest.as_str());
    let mut body = json!({
        "title": l.title,
        // `false`: the page shows "Do this in the local app" and `local_reason`.
        "runs_here": local_reason.is_none(),
        "local_reason": local_reason,
        "html": render(html, &m.id),
        "hint_html": hint.as_deref().map(|h| render(h, &m.id)),
        "work_area": l.work_area,
        "editable": l.editable,
        "revision": l.revision,
        "run": l.run.is_some(),
        // A terminal lesson with `[setup]`: the page runs the preflight
        // (`POST /api/pty/…/ready`) first, which sets the lesson up.
        "setup": l.setup.is_some(),
        // Whether the Run button shows: the lesson's Run works here.
        "run_here": run_here(&state, l),
        "project": l.project,
        "builds_on": builds_on,
        "chapter": {"title": c.title, "index": t.ci + 1, "lessons": strip},
        "goals": goals,
        "stretch": stretch,
        "answer_boxes": answer_boxes,
        // Files with a `.conflict` copy from another device (design §3.11).
        "conflicts": conflicts,
        "xp": xp,
    });
    // A choice lesson's questions and lettered options; never its key.
    if let CheckSpec::Choice { items } = &l.check {
        body["choice_items"] = choice_items(items, &m.id);
    }
    // A setup lesson's `tool` check (design section 3.4): the command the
    // learner runs, whether this app may run it itself (the local app
    // only), and the OS family it runs on, which the page compares with
    // the practice OS: a browser on another computer (an SSH tunnel) may
    // not share it. The server sends no OS of its own.
    // `display`: what the learner types on an OS family, where that differs.
    if let CheckSpec::Tool {
        command, display, ..
    } = &l.check
    {
        let direct_ok = !state.is_server() && cfg!(feature = "local");
        let app_os = (!state.is_server()).then(crate::platform::os_family);
        body["tool"] = json!({"command": command, "display": display, "direct_ok": direct_ok, "app_os": app_os});
    }
    // The course's setup lesson: while it isn't passed, the page says
    // "Finish Get set up first". It never locks this one.
    if let Some(s) = l.needs_setup.as_deref().and_then(|k| m.lesson(k)) {
        body["needs_setup"] =
            json!({"key": s.key, "title": s.title, "done": done.contains(&s.key)});
    }
    if let Some(s) = &story {
        let section = |md: &Option<String>| md.as_deref().map(|md| render(md, &m.id));
        body["story"] = json!(true);
        body["brief_html"] = json!(section(&s.brief));
        // The final question and its hint: not before a good ending
        // (D12). The story route sends the question once there, and
        // `POST …/hint` the hint.
        let unlocked = match &g {
            Some(g) if local_reason.is_none() => final_question_gate(&state, g, &t).is_ok(),
            _ => false,
        };
        body["final_question_html"] = json!(section(&s.final_question).filter(|_| unlocked));
        if !unlocked {
            body["hint_html"] = Value::Null;
        }
    }
    // A member never gets the hint in the lesson JSON, only whether and
    // when it opens; `POST …/hint` serves it once it has.
    if let Some(Gate::Event(team)) = &g {
        let (wrong, _) = table_hint(&state, team, &t, &events)?;
        let after = team.view.event.settings.hint_unlock_after;
        if let Some(obj) = body.as_object_mut() {
            obj.remove("hint_html");
        }
        body["hint"] = json!(HintStatus::new(hint.is_some(), wrong, after));
    }
    if let (Some(user), Some(g)) = (&user, &g) {
        record_open(&state, user, g, &t);
    }
    Ok(Json(body).into_response())
}

/// The server's `lesson_opens` row for a lesson GET (Plan 2g, spec §3.9):
/// only for the person's own lesson (`Gate::Own`, never a table's view;
/// the locked card has returned before this), and never for anyone
/// holding admin or facilitator (D5). At most one per lesson per rolling
/// 24 h ([`ProgressStore::record_open`]). A failure is logged and the
/// lesson is still served (D4). The local role has no users, so it never
/// records: a local learner's lesson time uses the first attempt.
///
/// [`ProgressStore::record_open`]: crate::progress::ProgressStore::record_open
fn record_open(state: &AppState, user: &User, g: &Gate, t: &Target) {
    let own = matches!(g, Gate::Own { .. });
    let staff = user.at_least(UserRole::Facilitator);
    if !state.is_server() || !own || staff {
        return;
    }
    let lesson_id = t.module().lesson_id(t.lesson());
    if let Err(e) = state
        .store
        .record_open(&user.id, &lesson_id, event_time(state))
    {
        use std::io::Write;
        // Never panics, as the server's log sink.
        let _ = writeln!(
            std::io::stderr(),
            "trainer: couldn't record a lesson open: {e}"
        );
    }
}

async fn read_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key, name)): Path<(String, String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::View)?;
    refuse_unless_runs_here(&state, &t)?;
    // A story lesson's files (scenes, facts, its saved path) are not the
    // learner's to read: only the final answer and a `.conflict` copy.
    let l = t.lesson();
    if l.work_area == WorkArea::Story
        && name != ANSWER_FILE
        && !(name.ends_with(crate::accounts::files::CONFLICT_SUFFIX) && may_store(l, &name))
    {
        return Err(error(StatusCode::NOT_FOUND, format!("there is no {name}")));
    }
    let (content, seq) = state
        .work
        .read(g.learner_id(), t.module(), t.lesson(), &name)
        .map_err(work_error)?;
    // `seq` (null for a starter) goes back as `base_seq` on the next save.
    let mut body = json!({"name": name, "content": content, "seq": seq});
    // Another device's answer boxes: parsed, so "Use it" can save them
    // through the answers route.
    if name == conflict_name(ANSWERS_FILE) {
        body["answers"] = json!(parse_answers_file(&content).ok());
    }
    // A copy's identity, for a Dismiss or Use it of exactly this one (on
    // disk there is no `seq`: Plan 2f N13).
    if name.ends_with(crate::accounts::files::CONFLICT_SUFFIX) {
        body["digest"] = json!(copy_digest(&content));
    }
    Ok(Json(body).into_response())
}

#[derive(Deserialize)]
struct FileBody {
    content: String,
    /// The `seq` the page read; absent or null when it read the starter.
    #[serde(default)]
    base_seq: Option<i64>,
}

async fn write_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key, name)): Path<(String, String, String)>,
    ApiJson(body): ApiJson<FileBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::SaveFile)?;
    refuse_unless_runs_here(&state, &t)?;
    let saved = state
        .work
        .write(
            g.learner_id(),
            t.module(),
            t.lesson(),
            &name,
            &body.content,
            body.base_seq,
        )
        .map_err(work_error)?;
    Ok(Json(saved_json(&saved)).into_response())
}

#[derive(Deserialize)]
struct DismissQuery {
    /// The `seq` the page read the copy at: a copy stored at another one
    /// (replaced since it was shown) is kept, with 409 (Plan 2f N8).
    #[serde(default)]
    seq: Option<i64>,
    /// The digest of the copy as read (`read_file`'s `digest`): on disk,
    /// where there is no `seq`, a copy with other content is kept (N13).
    #[serde(default)]
    digest: Option<String>,
}

/// Dismisses another device's `.conflict` copy; only such a name.
async fn dismiss_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key, name)): Path<(String, String, String)>,
    Query(q): Query<DismissQuery>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::SaveFile)?;
    refuse_unless_runs_here(&state, &t)?;
    state
        .work
        .dismiss(
            g.learner_id(),
            t.module(),
            t.lesson(),
            &name,
            &Seen {
                seq: q.seq,
                digest: q.digest,
            },
        )
        .map_err(work_error)?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct CheckBody {
    #[serde(default)]
    answer: Option<String>,
    /// The boxes of an `answers` lesson, in item order.
    #[serde(default)]
    answers: Option<Vec<String>>,
    /// The `seq` of the draft the page read, as on a file save.
    #[serde(default)]
    base_seq: Option<i64>,
    /// A `tool` lesson's practice OS family as the page shows it
    /// (`windows`, `macos` or `linux`), so a message names the command the
    /// page told the learner to run (its `display`); anything else is
    /// ignored, and without it the message names `command`.
    #[serde(default)]
    os: Option<String>,
    /// Set by the direct run (`POST …/tool`), never by the page: the output
    /// came from running the command here, and no paste box is shown.
    #[serde(skip)]
    direct: bool,
}

/// The typed boxes of an `answers` lesson; `None` for any other lesson,
/// a `choice` one included (its questions aren't boxes).
fn answer_items(l: &Lesson) -> Option<&[AnswerItem]> {
    match &l.check {
        CheckSpec::Answers { items } => Some(items),
        _ => None,
    }
}

/// A choice lesson's questions as the page gets them (design section
/// 3.5): label, question, whether it is a stretch goal, how many options
/// to choose and the lettered options, Markdown rendered as hints are.
/// Never which options are correct, nor their `why` lines.
pub(super) fn choice_items(items: &[ChoiceItem], module_id: &str) -> Value {
    items
        .iter()
        .map(|i| {
            let options: Vec<Value> = i
                .options
                .iter()
                .enumerate()
                .map(|(n, o)| {
                    json!({"letter": letter(n).to_string(), "text_html": render(&o.text, module_id)})
                })
                .collect();
            json!({
                "label": i.label,
                "question_html": render(&i.question, module_id),
                "optional": i.optional,
                "choose": i.choose(),
                "options": options,
            })
        })
        .collect()
}

/// A check outcome as the page gets it: each passed choice question's
/// `why` lines (raw Markdown in the outcome) rendered, as
/// `[{letter, html}]`.
fn outcome_json(outcome: &CheckOutcome, module_id: &str) -> Result<Value, ApiError> {
    let mut v = serde_json::to_value(outcome).map_err(internal)?;
    let goals = v.get_mut("criteria").and_then(Value::as_array_mut);
    for c in goals.into_iter().flatten() {
        let Some(why) = c.get("why").and_then(Value::as_array) else {
            continue;
        };
        let shown: Vec<Value> = why
            .iter()
            .map(|w| {
                let md = w["why"].as_str().unwrap_or("");
                json!({"letter": w["letter"], "html": render(md, module_id)})
            })
            .collect();
        c["why"] = Value::Array(shown);
    }
    Ok(v)
}

/// An answers draft from the client: never more answers than boxes (or
/// choice questions).
fn checked_answers(l: &Lesson, answers: &[String]) -> Result<(), ApiError> {
    let boxes = l.check.answer_labels().map_or(0, |labels| labels.len());
    if answers.len() > boxes {
        return Err(error(
            StatusCode::BAD_REQUEST,
            format!(
                "this lesson has {boxes} answer boxes, not {}",
                answers.len()
            ),
        ));
    }
    Ok(())
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// When a progress event happens: on the server, by `ServerState.clock`,
/// as the event log is (P9); in the local app, the system clock.
pub(super) fn event_time(state: &AppState) -> i64 {
    match server_state(state) {
        Some(server) => unix_seconds(server.clock.now()),
        None => now(),
    }
}

/// A progress event for the acting learner on `t`'s lesson ([`new_event`]).
fn event(state: &AppState, g: &Gate, t: &Target, kind: EventKind, detail: Value) -> Event {
    let m = t.module();
    new_event(
        state,
        g,
        &m.id,
        &m.version,
        m.lesson_id(t.lesson()),
        kind,
        detail,
    )
}

/// A progress event for the acting learner on lesson `lesson_id` of
/// `module_id` at `module_version`, now, under a new id. One written for
/// a table names the real person as `detail.actor_user_id`. The phone's
/// answers ([`super::offline`]) name their own id and time.
pub(super) fn new_event(
    state: &AppState,
    g: &Gate,
    module_id: &str,
    module_version: &str,
    lesson_id: String,
    kind: EventKind,
    mut detail: Value,
) -> Event {
    if let Some(actor) = g.actor_user_id() {
        detail["actor_user_id"] = json!(actor);
    }
    Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        learner_id: g.learner_id().to_string(),
        device_id: state.device_id.clone(),
        module_id: module_id.to_string(),
        module_version: module_version.to_string(),
        lesson_id,
        kind,
        detail,
        at: event_time(state),
    }
}

/// An attempt's `detail` for `outcome` on `l`, before its `failures`.
pub(super) fn attempt_detail(
    outcome: &CheckOutcome,
    l: &Lesson,
    blank: bool,
    fault: bool,
) -> Value {
    let tally = outcome.tally_for(&l.check);
    json!({
        "passed": outcome.passed,
        "right": tally.right,
        "of": tally.of,
        "optional_met": tally.optional_met,
        "blank": blank,
        "fault": fault,
        // Read only by Insights, to tell attempts at an older version
        // of the lesson from current ones. Older apps keep it as sent.
        "revision": l.revision,
    })
}

/// A pass's `detail` on `l`.
pub(super) fn pass_detail(l: &Lesson) -> Value {
    json!({"revision": l.revision})
}

/// Why a check that ran while its member was moved, removed or the event
/// closed records nothing (Task 3 review M3).
const TABLE_CHANGED: &str = "Your table changed while this was checking. Check again.";

/// What running a check gave, before anything is saved or recorded.
struct Ran {
    outcome: CheckOutcome,
    /// An event check's draft, saved once the check may be recorded.
    draft: Option<crate::work_store::Draft>,
    /// A practice check's draft, saved before it ran.
    saved: Option<Saved>,
    blank: bool,
    /// The run couldn't be set up (M7).
    fault: bool,
}

async fn check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    OptionalJson(body): OptionalJson<CheckBody>,
) -> ApiResult {
    let body = check_and_record(state, headers, id, key, body.unwrap_or_default()).await?;
    Ok(Json(body).into_response())
}

/// [`check`]'s work: runs the lesson's check on `body` (or the stored
/// work), records the attempt and any pass, and answers the outcome.
async fn check_and_record(
    state: AppState,
    headers: HeaderMap,
    id: String,
    key: String,
    body: CheckBody,
) -> Result<Value, ApiError> {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::Check)?;
    refuse_unless_runs_here(&state, &t)?;
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Check)?;
    let story = final_question_gate(&state, &g, &t)?;
    let CheckBody {
        answer,
        answers,
        base_seq,
        os,
        direct,
    } = body;
    let tool_os = os.filter(|o| matches!(o.as_str(), "windows" | "macos" | "linux"));
    let tool_mode = if direct {
        ToolMode::Direct
    } else {
        ToolMode::Pasted
    };
    // `answers` belongs to answers and choice lessons only; other lessons
    // ignore it.
    let answers = answers.filter(|_| t.lesson().check.stores_answers());
    if let Some(a) = &answers {
        checked_answers(t.lesson(), a)?;
    }

    // Before the learner's files or the module's are read for it. The
    // quota and the run log are the person's, never their table's (P10).
    let (m, l) = (t.module(), t.lesson());
    let runs_code = !l.work_area.keeps_answer() && l.check.runs_code();
    refuse_over_quota(&state, m, l, &who.id, "check", runs_code)?;

    // The work checked is the acting learner's (a member's table's).
    let (st, lid, uid) = (state.clone(), g.learner_id().to_string(), who.id.clone());
    let save_first = g.saves_draft_before_check();
    let (t, outcome, refusal) = tokio::task::spawn_blocking(move || {
        let mut refusal = None;
        let run = || -> Result<Ran, ApiError> {
            let (m, l) = (t.module(), t.lesson());
            let inputs = match st.work.check_inputs(&lid, m, l, answer, answers, base_seq) {
                // A saved file that doesn't read isn't an answer: blank.
                Err(WorkError::BadAnswers(msg)) => {
                    return Ok(Ran {
                        outcome: CheckOutcome::from_failures(vec![msg]),
                        draft: None,
                        saved: None,
                        blank: true,
                        fault: false,
                    })
                }
                r => r.map_err(work_error)?,
            };
            let blank = inputs.is_blank(l);
            let (draft, saved) = match inputs.draft {
                Some(d) if save_first => (
                    None,
                    Some(st.work.save_draft(&lid, m, l, &d).map_err(work_error)?),
                ),
                d => (d, None),
            };
            let (answer, answers) = (inputs.answer.as_deref(), inputs.answers.as_deref());
            // A `tool` check runs nothing: it reads the output, naming the
            // command for the learner's OS and the mode in its messages.
            // On the server the learner's files, if any, go to the sandbox.
            let (outcome, fault) = if let CheckSpec::Tool { .. } = &l.check {
                let text = answer.unwrap_or("");
                (
                    check_tool_output_as(&l.check, text, tool_os.as_deref(), tool_mode),
                    false,
                )
            } else {
                match role_exec(&st, m, l, inputs.work_files, &uid, "check") {
                    Ok(exec) => {
                        let o = run_in_with(m, l, &inputs.dir, answer, answers, exec.get());
                        refusal = exec.refusal();
                        (o, exec.fault())
                    }
                    Err(why) => (CheckOutcome::from_failures(vec![why]), true),
                }
            };
            Ok(Ran {
                outcome,
                draft,
                saved,
                blank,
                fault,
            })
        };
        let outcome = run();
        (t, outcome, refusal)
    })
    .await
    .map_err(join_error)?;
    // A refused check ran nothing: it is not an attempt.
    if let Some(r) = refusal {
        return Err(r);
    }
    let Ran {
        mut outcome,
        draft,
        saved,
        blank,
        fault,
    } = outcome?;

    // The check ran for a while: read the gate again before saving the
    // draft or recording, so a pause, close, move or removal in the
    // meantime changes nothing for the old table (M3).
    let again = gate(&state, &who, &t, event_gate::Action::Check)?;
    if !event_gate::same_table(&g, &again) {
        return Err(error(StatusCode::CONFLICT, TABLE_CHANGED));
    }
    let saved = match &draft {
        Some(d) => Some(
            state
                .work
                .save_draft(g.learner_id(), t.module(), t.lesson(), d)
                .map_err(work_error)?,
        ),
        None => saved,
    };
    let tally = outcome.tally_for(&t.lesson().check);
    let mut attempt = event(
        &state,
        &g,
        &t,
        EventKind::Attempt,
        attempt_detail(&outcome, t.lesson(), blank, fault),
    );
    // In an event the check's hint text waits for the lesson's hint to
    // open, this attempt counted (P6); the accusation says only how many
    // goals are right (Alex Q5).
    let mut count_only = false;
    if let Gate::Event(team) = &g {
        let (wrong, window) = table_hint(&state, team, &t, &table_events(&state, team)?)?;
        let lesson_id = t.module().lesson_id(t.lesson());
        let this = hints::is_wrong_answer(&attempt, &lesson_id, window, &state.device_id);
        let after = team.view.event.settings.hint_unlock_after;
        if !HintStatus::new(true, wrong + usize::from(this), after).unlocked {
            outcome = outcome.without_check_hints();
        }
        count_only = team
            .view
            .event
            .settings
            .accusation_lesson(t.module())
            .is_some_and(|a| a.key == t.lesson().key);
    }
    attempt.detail["failures"] = json!(outcome.failures);
    if let Some(story) = story {
        attempt.detail["story"] = story;
    }
    let prefs = learner_prefs(&state, &who)?;
    let game = !prefs.game_off();
    // The avatars a pass unlocks (Avatars_Design section 5): the learner's
    // own lessons only, never a table's, and only with the game layer on,
    // the theme's included. The courses they can see are read before
    // anything is recorded, so a failure here leaves no attempt without
    // its pass.
    let set = state.modules.snapshot();
    let visible: Option<Vec<&Module>> = if outcome.passed
        && matches!(g, Gate::Own { .. })
        && avatars_game(&state, &headers, &prefs)
    {
        let viewer = viewer(&state, &headers)?;
        Some(set.modules.iter().filter(|m| viewer.sees(&m.id)).collect())
    } else {
        None
    };
    state.store.append(&attempt).map_err(internal)?;
    let mut xp_awarded = 0;
    let mut new_avatars = Vec::new();
    if outcome.passed {
        let pass = event(&state, &g, &t, EventKind::Passed, pass_detail(t.lesson()));
        (xp_awarded, new_avatars) = state
            .store
            .append_after(&pass, |history| {
                let xp = game::xp_for_new_pass(history, t.module(), t.lesson());
                let unlocked = visible
                    .as_deref()
                    .map_or_else(Vec::new, |modules| pass_unlocks(history, modules, &t, xp));
                (xp, unlocked)
            })
            .map_err(internal)?;
    }
    let mut body = if count_only {
        json!({
            "passed": outcome.passed,
            "right": tally.right,
            "of": tally.of,
            "optional_met": tally.optional_met,
        })
    } else {
        outcome_json(&outcome, &t.module().id)?
    };
    if game {
        body["xp_awarded"] = json!(xp_awarded);
    }
    // Present only on the pass that crossed a line.
    if !new_avatars.is_empty() {
        body["new_avatars"] = json!(new_avatars);
    }
    // The saved draft's `seq` for the next Check, and any conflict copy.
    if let Some(saved) = saved {
        body["seq"] = json!(saved.seq);
        body["conflict"] = json!(saved.conflict);
    }
    Ok(body)
}

/// The avatars a pass of `t` earning `xp` unlocks, over the visible
/// `modules`, with `history` the learner's events before it. The standing
/// before is worked out once (one sort, one scan); the one after adds the
/// pass's XP and the passed course's done count, which is what
/// [`avatars::Standing::of`] would give with the pass added (a test holds
/// the two together) for the cost of one course's lessons.
fn pass_unlocks(history: &[Event], modules: &[&Module], t: &Target, xp: u32) -> Vec<Value> {
    let before = avatars::Standing::of(history, modules);
    let key = &t.lesson().key;
    // Only a course they can see counts, as in `/api/progress`.
    let after = match modules.iter().find(|m| m.id == t.module().id) {
        Some(m) => {
            let mut done = done_keys(history, m);
            if m.lesson(key).is_some() {
                done.insert(key.clone());
            }
            before.after_pass(xp, m, &done)
        }
        None => before,
    };
    avatars::newly_unlocked(&before, &after)
}

/// A direct run's body: the `seq` of the answer the page read, as a Check
/// sends it.
#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ToolBody {
    #[serde(default)]
    base_seq: Option<i64>,
}

/// `POST …/tool`, the local app only (design section 3.4): runs a `tool`
/// lesson's command on this computer, mapped for the OS
/// (`platform::prepare_command`, through `run_process`), for at most
/// [`TOOL_TIMEOUT_SECS`], its whole process tree ended after; then its
/// stdout and stderr, at most 64 KiB ([`cap_output`], saying so when cut),
/// are checked and recorded exactly as pasted output would be, and
/// answered with the outcome and `output`. A program that can't start,
/// doesn't finish in time or whose output couldn't be read in full is a
/// failed outcome with the reason, not recorded. 404 for any other lesson.
/// A downloaded module asks for trust first ([`Action::Tool`]).
async fn tool(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    OptionalJson(body): OptionalJson<ToolBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let CheckSpec::Tool { command, .. } = &t.lesson().check else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has no tool to check",
        ));
    };
    let (command, spec) = (command.clone(), t.lesson().check.clone());
    let g = gate(&state, &who, &t, event_gate::Action::Check)?;
    // It starts the module's program: a download asks first, always.
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Tool)?;
    let (st, argv) = (state.clone(), command.clone());
    let ran = tokio::task::spawn_blocking(move || {
        let (m, l) = (t.module(), t.lesson());
        let dir = st
            .workspace
            .ensure(g.learner_id(), m, l)
            .map_err(io_error)?;
        let exec = role_exec(&st, m, l, None, &who.id, "run").map_err(internal)?;
        with_context_exec(m, l, &dir, None, None, exec.get(), |ctx| {
            run_process(&argv, TOOL_TIMEOUT_SECS, ctx)
        })
        .map_err(internal)
    })
    .await
    .map_err(join_error)??;
    let failed = |why: String| {
        let out = json!({"passed": false, "failures": [why], "criteria": null, "output": null});
        Ok(Json(out).into_response())
    };
    // A direct run is on this computer, so the learner types the lesson's
    // command for this OS; the page shows no paste box in this mode.
    let os = crate::platform::os_family();
    let shown = || shown_command(&spec, Some(os)).unwrap_or_else(|| command_text(&command));
    let output = match ran {
        Ok(p) if p.timed_out => return failed(direct_timeout_message(&shown())),
        // A pipe read only in part may have lost the version: not checked.
        Ok(p) if p.output_lost => return failed(direct_unreadable_message(&shown())),
        Ok(p) => {
            let gap = !p.stdout.is_empty() && !p.stderr.is_empty() && !p.stdout.ends_with('\n');
            let joined = format!("{}{}{}", p.stdout, if gap { "\n" } else { "" }, p.stderr);
            cap_output(joined, p.truncated)
        }
        Err(why) => return failed(why),
    };
    let base_seq = body.unwrap_or_default().base_seq;
    let check = CheckBody {
        answer: Some(output.clone()),
        answers: None,
        base_seq,
        os: Some(os.to_string()),
        direct: true,
    };
    let mut out = check_and_record(state, headers, id, key, check).await?;
    out["output"] = json!(output);
    Ok(Json(out).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswersBody {
    answers: Vec<String>,
    /// The `seq` the page read the boxes at, as on a file save.
    #[serde(default)]
    base_seq: Option<i64>,
}

/// The lesson, if it is an answers lesson; otherwise 404. The event gate
/// comes first, then a lesson that can't be done in this role is a 409.
fn answers_lesson(
    state: &AppState,
    headers: &HeaderMap,
    who: &Learner,
    id: &str,
    key: &str,
    a: event_gate::Action,
) -> Result<(Target, Gate), ApiError> {
    let t = Target::find(state, headers, id, key)?;
    let g = gate(state, who, &t, a)?;
    refuse_unless_runs_here(state, &t)?;
    if !t.lesson().check.stores_answers() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has no answer boxes",
        ));
    }
    Ok((t, g))
}

/// The learner's saved answer boxes (design §3.7): kept in the working copy's
/// `answers.toml`, so a reload never loses them. Empty before the first save.
async fn read_answers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let (t, g) = answers_lesson(&state, &headers, &who, &id, &key, event_gate::Action::View)?;
    // A file that can't be read is reported, so the page can say so before
    // its next save replaces it.
    let (saved, seq) = state
        .work
        .read_answers(g.learner_id(), t.module(), t.lesson())
        .map_err(work_error)?;
    let (answers, problem) = match saved {
        Some(text) => match parse_answers_file(&text) {
            Ok(a) => (a, None),
            Err(e) => (vec![], Some(e.to_string())),
        },
        None => (vec![], None),
    };
    Ok(Json(json!({ "answers": answers, "problem": problem, "seq": seq })).into_response())
}

/// Saves the answer boxes as typed; practice, so it records no progress event.
async fn write_answers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    ApiJson(body): ApiJson<AnswersBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let (t, g) = answers_lesson(
        &state,
        &headers,
        &who,
        &id,
        &key,
        event_gate::Action::SaveDraft,
    )?;
    let (m, l) = (t.module(), t.lesson());
    checked_answers(l, &body.answers)?;
    let saved = state
        .work
        .write_answers(g.learner_id(), m, l, &body.answers, body.base_seq)
        .map_err(work_error)?;
    Ok(Json(saved_json(&saved)).into_response())
}

/// The learner opened the hint (design §3.9): recorded so the pass earns half XP.
/// A member's table gets it here, not in the lesson JSON, once it has made
/// `hint_unlock_after` wrong answers on the lesson (423 until then);
/// opening it again shows it again and records nothing more.
async fn hint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::Hint)?;
    refuse_unless_runs_here(&state, &t)?;
    let story = final_question_gate(&state, &g, &t)?.is_some();
    let detail = json!({"revision": t.lesson().revision});
    if let Gate::Event(team) = &g {
        let Some(text) = learner_sections(&t.lesson().body_md).1 else {
            return Err(error(StatusCode::NOT_FOUND, "this lesson has no hint"));
        };
        let (wrong, _) = table_hint(&state, team, &t, &table_events(&state, team)?)?;
        let after = team.view.event.settings.hint_unlock_after;
        if !HintStatus::new(true, wrong, after).unlocked {
            return Err(error(StatusCode::LOCKED, hints::hint_locked(after, wrong)));
        }
        // Recorded once, under the store's lock, however many open it at
        // once (M6).
        let (lesson_id, device) = (t.module().lesson_id(t.lesson()), state.device_id.clone());
        state
            .store
            .append_unless(
                &event(&state, &g, &t, EventKind::Hinted, detail),
                |history| hints::hint_opened(history, &lesson_id, &device),
            )
            .map_err(internal)?;
        return Ok(Json(json!({"hint_html": render(&text, &t.module().id)})).into_response());
    }
    // A story lesson's hint isn't in its lesson JSON before a good
    // ending, so it comes back here, as an event's does.
    let text = learner_sections(&t.lesson().body_md).1;
    if story && text.is_none() {
        return Err(error(StatusCode::NOT_FOUND, "this lesson has no hint"));
    }
    state
        .store
        .append(&event(&state, &g, &t, EventKind::Hinted, detail))
        .map_err(internal)?;
    match text {
        Some(text) if story => {
            Ok(Json(json!({"hint_html": render(&text, &t.module().id)})).into_response())
        }
        _ => Ok(StatusCode::NO_CONTENT.into_response()),
    }
}

/// Why a story lesson's final question, its hint and Show answer are
/// refused before a good ending (D12).
const REACH_GOOD_ENDING: &str = "reach a good ending first";

/// The longest path the story route takes, or replays from a stored
/// `story_path.txt` (a longer one is cut here): far past any real story's,
/// so a stored path stays small.
const MAX_STORY_STEPS: usize = 500;

/// A stored story path as read: cut to [`MAX_STORY_STEPS`], with its
/// `seq` and why it was cut.
struct StoredPath {
    path: Vec<String>,
    seq: Option<i64>,
    cut: Option<String>,
}

/// The acting learner's stored story path. A file that can't be read is
/// empty.
fn stored_story_path(
    state: &AppState,
    learner: &str,
    m: &Module,
    l: &Lesson,
) -> Result<StoredPath, ApiError> {
    let (path, seq) = state
        .work
        .read_story_path(learner, m, l)
        .map_err(work_error)?;
    let (path, cut) = capped(path);
    Ok(StoredPath { path, seq, cut })
}

/// `path` cut to [`MAX_STORY_STEPS`], and why, if it was.
fn capped(mut path: Vec<String>) -> (Vec<String>, Option<String>) {
    if path.len() <= MAX_STORY_STEPS {
        return (path, None);
    }
    path.truncate(MAX_STORY_STEPS);
    let why = format!("a story path has at most {MAX_STORY_STEPS} steps");
    (path, Some(why))
}

/// The text of each choice the best path takes, in order: one fewer than
/// its scenes. Each is the first choice to the next scene whose `needs`
/// are known by then, as the engine takes it.
fn best_choices<'a>(story: &'a Story, best: &[String]) -> Vec<&'a str> {
    let mut known: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for pair in best.windows(2) {
        let Some(scene) = story.scenes.get(&pair[0]) else {
            break;
        };
        known.extend(scene.reveals.iter().map(String::as_str));
        let Some(c) = scene
            .choices
            .iter()
            .find(|c| c.to == pair[1] && c.needs.iter().all(|n| known.contains(&n.as_str())))
        else {
            break;
        };
        out.push(c.text.as_str());
    }
    out
}

/// A story lesson's story; 404 for any other lesson.
fn story_of(l: &Lesson) -> Result<&Story, ApiError> {
    match (&l.story, l.work_area) {
        (Some(s), WorkArea::Story) => Ok(s),
        _ => Err(error(StatusCode::NOT_FOUND, "this lesson is not a story")),
    }
}

/// The final-question gate (D12, D13): for a story lesson, the acting
/// learner's saved path, replayed, must end at a good ending, or 409. It
/// gives that path's `story` detail for the answer's attempt; `None` for
/// a lesson that isn't a story.
fn final_question_gate(state: &AppState, g: &Gate, t: &Target) -> Result<Option<Value>, ApiError> {
    let l = t.lesson();
    if l.work_area != WorkArea::Story {
        return Ok(None);
    }
    let locked = || error(StatusCode::CONFLICT, REACH_GOOD_ENDING);
    let story = story_of(l).map_err(|_| locked())?;
    let path = stored_story_path(state, g.learner_id(), t.module(), l)?.path;
    match replay(story, &path) {
        Ok(at) if at.ending == Some(Ending::Good) => Ok(Some(json!({
            "ending": at.path.last(),
            "kind": "good",
            "steps": at.path.len(),
            "best_steps": best_path(story).map(|b| b.len()),
        }))),
        _ => Err(locked()),
    }
}

/// `path` replayed, or the longest prefix of it that replays, with why the
/// rest was cut. An empty path, or one with no valid step, is the start.
fn replay_prefix(story: &Story, path: &[String]) -> Result<(StoryState, Option<String>), ApiError> {
    let start = ["start".to_string()];
    let asked = if path.is_empty() { &start[..] } else { path };
    let (e, prefix) = match replay(story, asked) {
        Ok(at) => return Ok((at, None)),
        Err(cut) => cut,
    };
    let reason = match e {
        ReplayError::UnknownScene { step } => {
            format!("step {} is a scene this story doesn't have", step + 1)
        }
        ReplayError::NotAChoice { step: 0 } => "a path starts at the first scene".to_string(),
        ReplayError::NotAChoice { step } => {
            format!("step {} isn't a choice step {step} offers", step + 1)
        }
        ReplayError::PastEnding { step } => format!("the story ended at step {step}"),
        ReplayError::Empty => "the path has no scenes".to_string(),
    };
    if !prefix.path.is_empty() {
        return Ok((prefix, Some(reason)));
    }
    // Only an unvalidated story (the local app's `--modules`) gets here.
    let at = replay(story, &start)
        .map_err(|_| error(StatusCode::CONFLICT, crate::story::check::NO_START))?;
    Ok((at, Some(reason)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoryBody {
    /// The scene ids visited, from `start`; empty resumes the saved path.
    #[serde(default)]
    path: Vec<String>,
}

/// The story route (Adventure_Design §2, §3.3, D13): replays the posted
/// path (empty: the saved one) against the story, saves what replays, and
/// answers the scene it reaches. A path the story refuses is cut to its
/// valid prefix, saved and answered with `truncated`, never an error. A
/// fatal ending records one `attempt` when this POST moved the saved path
/// onto it: a reload, or a resume of a path another device synced, never
/// records, and every fresh arrival (after Start again too) does.
async fn story(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    ApiJson(body): ApiJson<StoryBody>,
) -> ApiResult {
    blocking(move || story_body(state, headers, id, key, body.path)).await
}

fn story_body(
    state: AppState,
    headers: HeaderMap,
    id: String,
    key: String,
    asked: Vec<String>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    // It may record an ending's attempt, so it is gated as a Check is.
    let g = gate(&state, &who, &t, event_gate::Action::Check)?;
    refuse_unless_runs_here(&state, &t)?;
    let (m, l) = (t.module(), t.lesson());
    let story = story_of(l)?;
    if asked.len() > MAX_STORY_STEPS {
        return Err(error(
            StatusCode::BAD_REQUEST,
            format!("a story path has at most {MAX_STORY_STEPS} steps"),
        ));
    }
    let lid = g.learner_id();
    let StoredPath {
        path: saved,
        seq,
        cut,
    } = stored_story_path(&state, lid, m, l)?;
    let resume = asked.is_empty();
    let asked = if resume { &saved } else { &asked };
    let (mut at, mut truncated) = replay_prefix(story, asked)?;
    if resume && truncated.is_none() {
        truncated = cut.clone();
    }
    // Whether this POST moves the saved path: only then can it arrive at
    // an ending. A resume replays the saved path and moves nothing, even
    // when it cuts it.
    let mut moved = false;
    // A stored path that was cut is saved again, cut.
    if at.path != saved || cut.is_some() {
        let (stored, ours) = state
            .work
            .save_story_path(lid, m, l, &at.path, seq)
            .map_err(work_error)?;
        moved = ours && !resume && at.path != saved;
        // Another writer got there first: answer from the path a later
        // check will read, not from the one that lost.
        if stored != at.path {
            let (stored, cut) = capped(stored);
            (at, truncated) = replay_prefix(story, &stored)?;
            truncated = truncated.or(cut);
        }
    }
    let here = at.path.last().expect("a replayed path has a scene");
    let scene = &story.scenes[here];
    let steps = at.path.len();

    if moved && scene.ending == Some(Ending::Fatal) {
        let detail = json!({
            "passed": false,
            "blank": false,
            "fault": false,
            "revision": l.revision,
            "failures": [],
            "story": {
                "ending": here,
                "kind": "fatal",
                "decisive": scene.decisive,
                "steps": steps,
            },
        });
        state
            .store
            .append(&event(&state, &g, &t, EventKind::Attempt, detail))
            .map_err(internal)?;
    }

    let choices: Vec<Value> = at
        .visible
        .iter()
        .map(|&i| &scene.choices[i])
        .map(|c| json!({"text": c.text, "to": c.to}))
        .collect();
    let facts: Vec<&str> = at
        .facts
        .iter()
        .filter_map(|f| story.facts.iter().find(|x| x.id == *f))
        .map(|f| f.text.as_str())
        .collect();
    let ending = scene.ending.map(|kind| {
        // The decisive scene's last visit: the step to go back to.
        let decisive_step = scene
            .decisive
            .as_ref()
            .filter(|_| kind == Ending::Fatal)
            .and_then(|d| at.path.iter().rposition(|s| s == d))
            .map(|i| i + 1);
        json!({
            "kind": kind,
            "decisive_step": decisive_step,
            "better_html": scene.better_md.as_deref().map(|md| render(md, &m.id)),
        })
    });
    let good = scene.ending == Some(Ending::Good);
    // The final question is sent here, at a good ending, and in the lesson
    // GET only once the saved path ends at one (D12).
    let final_question_html = good
        .then(|| story_sections(&learner_sections(&l.body_md).0).final_question)
        .flatten()
        .map(|md| render(&md, &m.id));
    let review = match best_path(story) {
        Some(best) if good => json!({
            "steps": steps,
            "best_steps": best.len(),
            "detours": detours(story, &at.path, &best)
                .into_iter()
                .map(|(step, cost)| json!({"step": step, "cost": cost}))
                .collect::<Vec<_>>(),
            "best_choices": best_choices(story, &best),
            "best": best,
        }),
        _ => Value::Null,
    };
    Ok(Json(json!({
        "step": steps,
        // The whole path as saved, so another device can draw it again.
        "path": at.path,
        "scene": {
            "id": scene.id,
            "html": render(&scene.text_md, &m.id),
            "question": scene.question,
        },
        "choices": choices,
        "facts": facts,
        "ending": ending,
        "final_unlocked": good,
        "final_question_html": final_question_html,
        "review": review,
        "truncated": truncated.map(|reason| json!({"reason": reason})),
    }))
    .into_response())
}

/// The derived game state for the current learner (design §3.9).
async fn progress(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    // The read and the summary, off the async workers.
    blocking(move || progress_body(state, headers, q)).await
}

fn progress_body(state: AppState, headers: HeaderMap, q: HashMap<String, String>) -> ApiResult {
    let who = learner(&state, &headers)?;
    let tz = tz_param(&q)?;
    let events = state.store.events_for(&who.id).map_err(internal)?;
    // Only the courses this person can see count ([`visibility`]).
    let summary = with_visible_modules(&state, &headers, |modules| {
        game::summarise(&events, modules, tz, now())
    })?;
    let mut body = serde_json::to_value(&summary).map_err(internal)?;
    // The avatars (Avatars_Design section 5): the chosen one, always shown,
    // and every one with whether it is unlocked, from the same numbers.
    let prefs = learner_prefs(&state, &who)?;
    let standing =
        avatars::Standing::from_parts(summary.xp, summary.modules.iter().map(|m| m.complete));
    body["avatar"] = json!(avatars::resolve(prefs.avatar.as_deref()).id);
    body["avatars"] = serde_json::to_value(avatars::listing(&standing)).map_err(internal)?;
    let game = !prefs.game_off();
    if !game {
        hide_game(&mut body);
    } else if !theme_game(&state, &headers) {
        // A theme without the game layer: the page hides XP itself; the
        // locked avatars and their rules are not sent at all.
        avatars::hide_locked(&mut body["avatars"]);
    }
    body["game"] = json!(game);
    Ok(Json(body).into_response())
}

/// The `tz` query parameter: whole minutes east of UTC, 0 when absent.
fn tz_param(q: &HashMap<String, String>) -> Result<i32, ApiError> {
    match q.get("tz") {
        None => Ok(0),
        Some(v) => v
            .parse::<i32>()
            .ok()
            .filter(|n| (-840..=840).contains(n))
            .ok_or_else(|| {
                error(
                    StatusCode::BAD_REQUEST,
                    "tz must be whole minutes east of UTC, -840 to 840",
                )
            }),
    }
}

/// A course's completion certificate (Certificates_Design section 6) for
/// the current learner: what the page prints when it is earned, else how
/// far along they are. A course they can't see answers as an unknown id.
/// It shows whether or not the game layer is on: it is a record, not score.
async fn certificate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(q): Query<HashMap<String, String>>,
) -> ApiResult {
    blocking(move || certificate_body(state, headers, id, q)).await
}

fn certificate_body(
    state: AppState,
    headers: HeaderMap,
    id: String,
    q: HashMap<String, String>,
) -> ApiResult {
    let set = state.modules.snapshot();
    let viewer = viewer(&state, &headers)?;
    let m = set
        .modules
        .iter()
        .find(|m| m.id == id && viewer.sees(&m.id))
        .ok_or_else(|| error(StatusCode::NOT_FOUND, format!("no module {id:?}")))?;
    let who = learner(&state, &headers)?;
    let tz = tz_param(&q)?;
    let events = state.store.events_for(&who.id).map_err(internal)?;
    let body = match certificate::status(&events, m) {
        certificate::Progress::Complete {
            completed_at,
            lessons,
        } => {
            let prefs = learner_prefs(&state, &who)?;
            json!({
                "complete": true,
                "name": who.name,
                "phrase": certificate::phrase(m),
                "title": m.title,
                // The day in the `tz` offset (today's, from a browser), and
                // the moment itself so the page can use that date's own.
                "completed_on": certificate::date(completed_at, tz),
                "completed_at": completed_at,
                "lessons": lessons,
                "issuer": super::theme::app_name(&state),
                "avatar": avatars::resolve(prefs.avatar.as_deref()).id,
            })
        }
        certificate::Progress::Incomplete {
            done,
            total,
            remaining,
        } => json!({
            "complete": false,
            "title": m.title,
            "done": done,
            "total": total,
            "remaining": remaining,
        }),
    };
    Ok(Json(body).into_response())
}

/// Runs `f` on the courses this request's user can see ([`visibility`]):
/// every loaded module for someone who sees everything, else a copy of
/// just theirs.
pub(super) fn with_visible_modules<R>(
    state: &AppState,
    headers: &HeaderMap,
    f: impl FnOnce(&[Module]) -> R,
) -> Result<R, ApiError> {
    let set = state.modules.snapshot();
    let viewer = viewer(state, headers)?;
    if viewer.sees_everything() {
        return Ok(f(&set.modules));
    }
    let visible: Vec<Module> = set
        .modules
        .iter()
        .filter(|m| viewer.sees(&m.id))
        .cloned()
        .collect();
    Ok(f(&visible))
}

/// The Run button (design §3.7): runs the lesson's `[run]` table in the
/// learner's working copy ([`run_button`]) and returns its output. It is practice, not an
/// attempt, so it records no progress event.
async fn run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::Run)?;
    if state.is_server() {
        // Learner code runs on the server only in its sandbox, and only a
        // `[run] python` or `[run] sql` Run of a lesson that runs there.
        refuse_unless_runs_here(&state, &t)?;
        if !run_here(&state, t.lesson()) {
            return Err(local_only());
        }
        return server_run(state, who, g, t).await;
    }
    if t.lesson().run.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has nothing to run",
        ));
    }
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Run)?;
    let ws = state.workspace.clone();
    let out = tokio::task::spawn_blocking(move || {
        let (m, l) = (t.module(), t.lesson());
        let spec = l.run.as_ref().expect("checked above");
        let dir = ws.ensure(g.learner_id(), m, l).map_err(io_error)?;
        let exec = role_exec(&state, m, l, None, &who.id, "run").map_err(internal)?;
        let mut out = with_context_exec(m, l, &dir, None, None, exec.get(), |ctx| {
            run_button(spec, ctx)
        })
        .map_err(internal)?
        .map_err(internal)?;
        // Tracebacks name files by absolute path; show them relative to the
        // working copy, as the learner knows them (`File "main.py"`).
        let mut prefixes: Vec<String> = [std::path::absolute(&dir), std::fs::canonicalize(&dir)]
            .into_iter()
            .flatten()
            .map(|p| format!("{}/", p.display()))
            .collect();
        // Longest first: `/var/x/` is a substring of `/private/var/x/`.
        prefixes.sort_by_key(|p| std::cmp::Reverse(p.len()));
        for p in &prefixes {
            out.stdout = out.stdout.replace(p.as_str(), "");
            out.stderr = out.stderr.replace(p.as_str(), "");
        }
        Ok::<_, ApiError>(out)
    })
    .await
    .map_err(join_error)??;
    Ok(Json(out).into_response())
}

/// Run on the server: the acting learner's stored files (a member's
/// table's) in the sandbox, with only `/work` mounted, under `who`'s own
/// quota and run log (P10); the sandbox's executor shortens `/work/` in
/// the output.
async fn server_run(state: AppState, who: Learner, g: Gate, t: Target) -> ApiResult {
    let kind = match t.lesson().run.as_ref().and_then(|r| r.form()) {
        Some(RunForm::Sql { .. }) => "sql",
        _ => "run",
    };
    refuse_over_quota(&state, t.module(), t.lesson(), &who.id, kind, true)?;
    let (out, refusal) = tokio::task::spawn_blocking(move || {
        let (m, l) = (t.module(), t.lesson());
        let spec = l.run.as_ref().expect("checked by the caller");
        let files = state
            .work
            .work_files(g.learner_id(), m, l)
            .map_err(work_error)?;
        let exec = role_exec(&state, m, l, Some(files), &who.id, kind).map_err(internal)?;
        let out = with_context_exec(m, l, &l.dir, None, None, exec.get(), |ctx| {
            run_button(spec, ctx)
        });
        Ok::<_, ApiError>((out, exec.refusal()))
    })
    .await
    .map_err(join_error)??;
    // A refusal is a 429 or 503, never a 500 or a Run that failed.
    if let Some(r) = refusal {
        return Err(r);
    }
    let out = out.map_err(internal)?.map_err(internal)?;
    Ok(Json(out).into_response())
}

/// The files Show answer reveals: `answer.txt` for answer lessons, else the
/// editable files. A file the solution doesn't overlay is the starter, which
/// is what the validator checks too. A file the solution's `.removed` lists
/// is gone from the finished work, so it's named with `"deleted": true` and
/// its starter content is never shown. After them come the solution's files
/// that aren't starter files, with `"new": true`, so a move shows where the
/// file went; one that isn't UTF-8 text also has `"binary": true` and no
/// content. Then a terminal lesson's solution steps, as one `"Commands"`
/// entry. Last, when the solution sets file modes, one `"File modes"`
/// entry lists them (`kit/backup.sh: 750 (rwxr-x---)`).
fn solution_files(m: &Module, l: &Lesson) -> io::Result<Vec<Value>> {
    // A choice lesson's key is in the lesson: each question with its
    // letters, stretch questions included.
    if let (CheckSpec::Choice { items }, Some(key)) = (&l.check, l.check.choice_key()) {
        let content: String = items
            .iter()
            .zip(key)
            .map(|(i, k)| format!("{}: {}\n", i.label, k.replace(',', ", ")))
            .collect();
        return Ok(vec![json!({"name": "Answers", "content": content})]);
    }
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    let modes = crate::validate::modes::lesson_modes(m, l);
    let steps =
        crate::validate::steps::lesson_steps(m, l).filter(|_| l.work_area == WorkArea::Terminal);
    if !sol.is_dir() && modes.entries.is_empty() && steps.is_none() {
        return Ok(vec![]);
    }
    // An answers lesson shows each box with its answer, not the raw file.
    if let Some(items) = answer_items(l) {
        let path = sol.join(ANSWERS_FILE);
        if !path.is_file() {
            return Ok(vec![]);
        }
        let answers = parse_answers_file(&std::fs::read_to_string(path)?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        // A stretch box the solution leaves empty isn't shown.
        let content: String = items
            .iter()
            .zip(
                answers
                    .iter()
                    .map(String::as_str)
                    .chain(std::iter::repeat("")),
            )
            .filter(|(i, a)| !(i.optional && a.trim().is_empty()))
            .map(|(i, a)| format!("{}: {a}\n", i.label))
            .collect();
        return Ok(vec![json!({"name": "Answers", "content": content})]);
    }
    let names: Vec<&str> = match l.work_area {
        WorkArea::Answer | WorkArea::Story => vec!["answer.txt"],
        _ => l.editable.iter().map(String::as_str).collect(),
    };
    let removed = removed_list(l, &sol);
    let mut files = Vec::new();
    for name in names {
        if !l.work_area.keeps_answer() && removed.covers(name) {
            files.push(json!({"name": name, "content": "", "deleted": true}));
            continue;
        }
        let bad = |e| io::Error::new(io::ErrorKind::InvalidInput, e);
        let from_sol = safe_join(&sol, name).map_err(bad)?;
        let path = if from_sol.is_file() {
            from_sol
        } else {
            safe_join(&l.dir, name).map_err(bad)?
        };
        if path.is_file() {
            let content = std::fs::read_to_string(&path)?;
            files.push(json!({"name": name, "content": content}));
        }
    }
    if !l.work_area.keeps_answer() && sol.is_dir() {
        for name in new_solution_files(l, &sol)? {
            match String::from_utf8(std::fs::read(sol.join(&name))?) {
                Ok(content) => files.push(json!({"name": name, "content": content, "new": true})),
                // Not text (an image, say): named, never shown.
                Err(_) => {
                    files.push(json!({"name": name, "content": "", "new": true, "binary": true}))
                }
            }
        }
    }
    // A terminal lesson's commands (its `<lesson>.steps.sh`), as written,
    // comments included: for a Git task, the answer is what to type.
    if let Some(path) = steps {
        let content = std::fs::read_to_string(path)?;
        files.push(json!({"name": "Commands", "content": content}));
    }
    // The modes the finished work has, as `ls -l` shows them; the list
    // file itself is never shown.
    if !modes.entries.is_empty() {
        let content: String = modes
            .entries
            .iter()
            .map(|e| {
                let path = e.path.to_string_lossy().replace('\\', "/");
                let slash = if e.dir { "/" } else { "" };
                format!(
                    "{path}{slash}: {:03o} ({})\n",
                    e.mode,
                    crate::validate::modes::symbolic(e.mode)
                )
            })
            .collect();
        files.push(json!({"name": "File modes", "content": content}));
    }
    Ok(files)
}

/// The solution's files that aren't starter files, such as a file a terminal
/// task creates or moves (`archive/letter.txt`), as `/`-separated paths in
/// order. Names starting with `.` (`.removed`, a `.keep` placeholder) and
/// `__pycache__` folders are left out, as bundles leave them out, and links
/// are never followed.
fn new_solution_files(l: &Lesson, sol: &std::path::Path) -> io::Result<Vec<String>> {
    fn walk(dir: &std::path::Path, prefix: &str, out: &mut Vec<String>) -> io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let Some(name) = e.file_name().to_str().map(str::to_string) else {
                continue;
            };
            if name.starts_with('.') || name == "__pycache__" {
                continue;
            }
            let rel = format!("{prefix}{name}");
            let t = e.file_type()?;
            if t.is_dir() {
                walk(&e.path(), &format!("{rel}/"), out)?;
            } else if t.is_file() {
                out.push(rel);
            }
        }
        Ok(())
    }
    let starter: Vec<std::path::PathBuf> = l
        .editable
        .iter()
        .filter_map(|e| safe_join(std::path::Path::new(""), e).ok())
        .collect();
    let mut out = Vec::new();
    walk(sol, "", &mut out)?;
    out.retain(|p| {
        p != "answer.txt"
            && p != ANSWERS_FILE
            && !starter.iter().any(|s| s == std::path::Path::new(p))
    });
    out.sort();
    Ok(out)
}

/// Show answer (design §3.7): returns the lesson's solution read-only and
/// records a `revealed` event. The working copy is never touched.
async fn solution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::Solution)?;
    refuse_unless_runs_here(&state, &t)?;
    final_question_gate(&state, &g, &t)?;
    let files = solution_files(t.module(), t.lesson()).map_err(io_error)?;
    if files.is_empty() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has no solution to show",
        ));
    }
    state
        .store
        .append(&event(
            &state,
            &g,
            &t,
            EventKind::Revealed,
            json!({"revision": t.lesson().revision}),
        ))
        .map_err(internal)?;
    Ok(Json(json!({ "files": files })).into_response())
}

async fn reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &headers, &id, &key)?;
    let g = gate(&state, &who, &t, event_gate::Action::Reset)?;
    refuse_unless_runs_here(&state, &t)?;
    state
        .work
        .reset(g.learner_id(), t.module(), t.lesson())
        .map_err(work_error)?;
    Ok(Json(json!({"ok": true})).into_response())
}

/// Preview's check of `l` against its solution: with both features, check
/// scripts run in the built-in Python's sandbox, as a learner's check does
/// (design section 3.3); otherwise this build's default.
fn preview_run(state: &AppState, m: &Module, l: &Lesson) -> Result<CheckOutcome, String> {
    #[cfg(all(feature = "local", feature = "sandbox"))]
    {
        use crate::check::local_exec::LocalExec;
        crate::validate::run_against_solution_with(m, l, &|work| {
            let exec = LocalExec::for_check(state.python.as_deref(), m, l, || {
                crate::validate::editable_files(l, work)
                    .map_err(|e| format!("cannot read the working copy: {e}"))
            })?;
            Ok(Box::new(exec) as Box<dyn Exec>)
        })
    }
    #[cfg(not(all(feature = "local", feature = "sandbox")))]
    {
        let _ = state;
        crate::validate::run_against_solution(m, l)
    }
}

/// Preview mode (design §3.7): runs the lesson's check against its shipped solution.
async fn preview_check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let t = Target::find(&state, &headers, &id, &key)?;
    // Preview runs the lesson's check, whatever it is: never on the server.
    if state.is_server() {
        return Err(local_only());
    }
    refuse_untrusted(&state, t.module(), t.lesson(), Action::Preview)?;
    let module_id = t.module().id.clone();
    let res = tokio::task::spawn_blocking(move || preview_run(&state, t.module(), t.lesson()))
        .await
        .map_err(join_error)?;
    match res {
        Ok(outcome) => Ok(Json(outcome_json(&outcome, &module_id)?).into_response()),
        Err(msg) => Err(error(StatusCode::NOT_FOUND, msg)),
    }
}

#[cfg(test)]
mod tests {
    use super::render;

    /// A blocking task that panics answers a fixed 500: the panic text
    /// stays in the server's log, never in the body (R6 review, M4).
    #[tokio::test]
    async fn a_panicked_blocking_task_answers_a_fixed_500() {
        use super::{blocking, ApiError, INTERNAL_FAILURE};
        let e = blocking(|| -> Result<(), ApiError> { panic!("secret panic text") })
            .await
            .unwrap_err();
        assert_eq!(e.status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(e.message, INTERNAL_FAILURE);
        assert!(e.extra.is_none());
    }

    /// The server role never holds an executor that may start a host
    /// program, whatever the build holds: not for a check with the
    /// learner's files, nor for an answer check, nor for Run. The local app
    /// gets this build's default.
    #[test]
    fn server_role_never_gets_the_native_executor() {
        use super::{role_exec, AppState};
        use crate::server::{CookieSecure, ServerConfig};
        use crate::web::SharedModules;
        use std::sync::Arc;

        let (mods, errors) =
            crate::module::load_modules(std::path::Path::new("tests/fixtures_server"));
        assert!(errors.is_empty(), "{errors:?}");
        let m = mods.iter().find(|m| m.id == "mem").unwrap().clone();
        let shared = || Arc::new(SharedModules::new(mods.clone(), vec![]));
        let data = tempfile::tempdir().unwrap();
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![],
            trusted_proxies: vec![],
            cookie_secure: CookieSecure::Auto,
            data_dir: data.path().to_path_buf(),
            modules_dir: Some(data.path().to_path_buf()),
            facilitator_course_scope: Default::default(),
            update_check_hours: crate::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let server = AppState::server(shared(), config).unwrap();
        for l in m.lessons() {
            for files in [
                None,
                Some(vec![]),
                Some(vec![("notes.md".into(), b"x".to_vec())]),
            ] {
                let exec = role_exec(&server, &m, l, files, "u", "check").unwrap();
                assert!(!exec.get().runs_host_programs(), "{}", l.key);
            }
        }
        let local_dir = tempfile::tempdir().unwrap();
        let local = AppState::local(shared(), local_dir.path(), 4747, None).unwrap();
        let l = m.lessons().next().unwrap();
        let exec = role_exec(&local, &m, l, None, "u", "run").unwrap();
        assert_eq!(exec.get().runs_host_programs(), cfg!(feature = "local"));
    }
    use pulldown_cmark::{html, Event as Md, Options, Parser};

    /// The renderer before lesson images existed.
    fn render_without_images(md: &str) -> String {
        let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let events = Parser::new_ext(md, opts).map(|e| match e {
            Md::Html(s) | Md::InlineHtml(s) => Md::Text(s),
            e => e,
        });
        let mut out = String::new();
        html::push_html(&mut out, events);
        out
    }

    #[test]
    fn lessons_without_images_render_unchanged() {
        let mut seen = 0;
        for dir in ["modules", "tests/fixtures"] {
            let (mods, _) = crate::module::load_modules(std::path::Path::new(dir));
            for m in &mods {
                // OS blocks (design section 3.4) render as `<div data-os>`
                // by design, so a lesson with any is not compared.
                let plain = |l: &&crate::module::Lesson| {
                    !l.body_md.contains("![") && !l.body_md.contains("<!-- os:")
                };
                for l in m.lessons().filter(plain) {
                    seen += 1;
                    assert_eq!(
                        render(&l.body_md, &m.id),
                        render_without_images(&l.body_md),
                        "{}",
                        l.file.display()
                    );
                }
            }
        }
        assert!(seen > 20, "only {seen} lessons compared");
    }

    /// A few bundled lessons' rendered HTML (body and hint), as SHA-256,
    /// recorded with the renderer from before the link-scheme rule: the rule
    /// must not change them.
    #[test]
    fn bundled_lessons_render_as_before_the_link_rule() {
        use sha2::{Digest, Sha256};
        let snapshots = [
            (
                "modules/python",
                "hello",
                "87d73026585d140f336137c2f06e89bf3ef9bd3b4e04800266ad8481ac24dcf7",
            ),
            (
                "modules/sql",
                "select-columns",
                "0bf76a2375eb33224fb9d6d99736c49cfaa306d3516a2479dcb9ef95abd6fe49",
            ),
            (
                "modules/case-0",
                "upstream",
                "df0aa164be62adc60161bdf92d97d47ef6cb9d05e1a38d8be91a67a5ffee69c7",
            ),
            (
                "modules/shell",
                "what-is-a-folder",
                "ed68ac49375f6df95dc35183785532750fc0fc676f55a603fcaeb4eb836dcecf",
            ),
            (
                "modules/foundations",
                "grain",
                "0db7bd73cbabfb191d4fb48b27c11d0a8b82cf9d44d83d7e816b1a5523aed3bd",
            ),
        ];
        for (dir, key, want) in snapshots {
            let m = crate::module::load_module(std::path::Path::new(dir)).unwrap();
            let l = m.lesson(key).unwrap_or_else(|| panic!("{dir} {key}"));
            let (shown, hint) = crate::module::learner_sections(&l.body_md);
            let mut h = Sha256::new();
            h.update(render(&shown, &m.id));
            h.update(
                hint.as_deref()
                    .map(|h| render(h, &m.id))
                    .unwrap_or_default(),
            );
            let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(hex, want, "{dir} {key}");
        }
    }

    #[test]
    fn unsafe_link_schemes_render_as_text() {
        for md in [
            "[go](javascript:alert(1))",
            "[go](JavaScript:alert(1))",
            "[go](<java\tscript:alert(1)>)",
            "[go](&#106;avascript:alert(1))",
            "[go](<  javascript:alert(1)>)",
            "[go](data:text/html,x)",
            "[go](vbscript:msgbox)",
            "[go](file:///etc/passwd)",
            "[go][ref]\n\n[ref]: javascript:alert(1)",
            "[go](javascript:alert(1) \"title\")",
        ] {
            assert_eq!(render(md, "m"), "<p>go</p>\n", "{md:?}");
        }
        // An autolink keeps its text, the URL itself, as text.
        let html = render("<javascript:alert(1)>", "m");
        assert!(!html.contains("href"), "{html}");
        // Markup inside the link text stays; so do the links around it.
        assert_eq!(
            render("a [*b*](javascript:x) [c](https://example.com/) [d](#x) [e](x/y.md)", "m"),
            "<p>a <em>b</em> <a href=\"https://example.com/\">c</a> <a href=\"#x\">d</a> <a href=\"x/y.md\">e</a></p>\n"
        );
        assert_eq!(
            render("[m](mailto:a@example.com) [h](http://example.com) [p](//example.com/x)", "m"),
            "<p><a href=\"mailto:a@example.com\">m</a> <a href=\"http://example.com\">h</a> <a href=\"//example.com/x\">p</a></p>\n"
        );
    }

    #[test]
    fn image_alt_with_markup_is_plain_escaped_text() {
        let html = render("![a *big* `<dog>`](assets/d.png)", "m");
        assert!(
            html.contains(
                "<img src=\"/module-assets/m/d.png\" alt=\"a big &lt;dog&gt;\" loading=\"lazy\">"
            ),
            "{html}"
        );
        let html = render("![a <b>bold</b> one](https://x/y.png)", "m");
        assert_eq!(html, "<p>a &lt;b&gt;bold&lt;/b&gt; one</p>\n");
    }
}
