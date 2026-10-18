//! JSON endpoints under `/api`.

use std::collections::HashSet;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use pulldown_cmark::{html, Event as Md, Options, Parser, Tag};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{error, resolve_learner, ApiError, AppRole, AppState, ModuleSet};
use crate::check::answer::{parse_answers_file, ANSWERS_FILE};
use crate::check::command::run_process;
use crate::check::files::safe_join;
use crate::check::{runs_on_server, AnswerItem, CheckOutcome, CheckSpec};
use crate::game;
use crate::image::{alt_text, escape_html, image_ref, lesson_image, ImageKind, ImageRef};
use crate::module::{learner_sections, Lesson, Module, WorkArea};
use crate::process::LOCAL_ONLY;
use crate::progress::{Event, EventKind, Learner};
use crate::validate::{run_against_solution, run_in, with_context};
use crate::workspace::WorkspaceError;

type ApiResult = Result<Response, ApiError>;

/// The learner routes; in the server role they sit behind a session.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/modules", get(list_modules))
        .route("/api/load-errors", get(load_errors))
        .route("/api/modules/{id}", get(module_detail))
        .route("/api/lessons/{id}/{key}", get(lesson))
        .route(
            "/api/lessons/{id}/{key}/files/{*name}",
            get(read_file).put(write_file),
        )
        .route("/api/lessons/{id}/{key}/check", post(check))
        .route(
            "/api/lessons/{id}/{key}/answers",
            get(read_answers).put(write_answers),
        )
        .route("/api/lessons/{id}/{key}/hint", post(hint))
        .route("/api/progress", get(progress))
        .route("/api/lessons/{id}/{key}/reset", post(reset))
        .route("/api/lessons/{id}/{key}/run", post(run))
        .route("/api/lessons/{id}/{key}/solution", post(solution))
        .route("/api/lessons/{id}/{key}/preview-check", post(preview_check))
}

/// Routes outside the session layer. Lesson images need no session: the
/// module texts are not secret. `/api/learner` answers 401 itself in the
/// server role, so that the missing `POST` is a 405 for everyone, not a
/// 401 that hints it exists: the server's learners are accounts.
pub fn public_routes(role: AppRole) -> Router<AppState> {
    let learner = match role {
        AppRole::Local => get(get_learner).post(create_learner),
        AppRole::Server => get(get_learner),
    };
    Router::new()
        .route("/api/learner", learner)
        .route("/module-assets/{id}/{file}", get(module_asset))
}

/// 404 for any module asset that isn't served, whatever the reason.
pub(super) fn no_asset() -> Response {
    error(StatusCode::NOT_FOUND, "no such module asset").into_response()
}

/// A lesson image from the module's `assets/` (design §3.10): only a PNG,
/// WebP or JPEG of at most 1 MB whose bytes match its name, inside the
/// folder, served with the type its bytes prove.
async fn module_asset(
    State(state): State<AppState>,
    Path((id, file)): Path<(String, String)>,
) -> Response {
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

fn ws_error(e: WorkspaceError) -> ApiError {
    match e {
        WorkspaceError::NotEditable(_) => error(StatusCode::FORBIDDEN, e.to_string()),
        WorkspaceError::Io(e) => io_error(e),
    }
}

/// 409 "Do this in the local app": the lesson needs the learner's computer.
pub(super) fn local_only() -> ApiError {
    error(StatusCode::CONFLICT, LOCAL_ONLY)
}

/// The reason a module's lessons can't be done in this role, if any. Only
/// the server role refuses anything: a `requires = ["local"]` module.
fn module_refusal(state: &AppState, m: &Module) -> Option<&'static str> {
    (state.is_server() && m.requires.iter().any(|r| r == "local"))
        .then_some("this module needs the local app")
}

/// Whether the lesson can be done here; the error is the reason shown on
/// its card. Everything runs in the local role.
fn runs_here(state: &AppState, m: &Module, l: &Lesson) -> Result<(), &'static str> {
    if !state.is_server() {
        return Ok(());
    }
    match module_refusal(state, m) {
        Some(reason) => Err(reason),
        None => runs_on_server(l),
    }
}

/// Whether a module card can be started here: in the server role, not a
/// local-only module and at least one lesson the server can check.
fn module_runs_here(state: &AppState, m: &Module) -> bool {
    !state.is_server()
        || (module_refusal(state, m).is_none() && m.lessons().any(|l| runs_on_server(l).is_ok()))
}

/// Every acting route on a lesson calls this first: 409 when the lesson
/// can't be done in this role.
fn refuse_unless_runs_here(state: &AppState, t: &Target) -> Result<(), ApiError> {
    runs_here(state, t.module(), t.lesson()).map_err(|_| local_only())
}

pub(super) fn learner(state: &AppState, headers: &HeaderMap) -> Result<Learner, ApiError> {
    resolve_learner(state, headers)
        .map_err(internal)?
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "no learner"))
}

fn done_set(
    state: &AppState,
    headers: &HeaderMap,
    m: &Module,
) -> Result<HashSet<String>, ApiError> {
    match resolve_learner(state, headers).map_err(internal)? {
        Some(l) => state.store.done_lessons(&l.id, m).map_err(internal),
        None => Ok(HashSet::new()),
    }
}

/// A lesson located by index so it can move into blocking tasks without cloning.
pub(super) struct Target {
    set: Arc<ModuleSet>,
    mi: usize,
    ci: usize,
    li: usize,
}

impl Target {
    pub(super) fn find(state: &AppState, id: &str, key: &str) -> Result<Self, ApiError> {
        let set = state.modules.snapshot();
        let mi = set
            .modules
            .iter()
            .position(|m| m.id == id)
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

/// Serialises check-then-create so two first-run requests cannot both succeed.
static CREATE_LEARNER: Mutex<()> = Mutex::new(());

async fn create_learner(State(state): State<AppState>, Json(body): Json<NewLearner>) -> ApiResult {
    let name = body.name.trim().to_string();
    if name.is_empty() {
        return Err(error(StatusCode::BAD_REQUEST, "name must not be empty"));
    }
    let _lock = CREATE_LEARNER.lock().unwrap_or_else(|e| e.into_inner());
    if !state.store.learners().map_err(internal)?.is_empty() {
        return Err(error(StatusCode::CONFLICT, "a learner already exists"));
    }
    let l = state.store.create_learner(&name).map_err(internal)?;
    Ok(Json(l).into_response())
}

async fn list_modules(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    let set = state.modules.snapshot();
    let mut out = Vec::new();
    for m in set.modules.iter() {
        let done = done_set(&state, &headers, m)?;
        out.push(json!({
            "id": m.id,
            "title": m.title,
            "kind": m.kind,
            "summary": m.summary,
            "requires": m.requires,
            "glyph": m.glyph,
            "accent": m.accent,
            "total": m.lessons().count(),
            "done": done.len(),
            "runs_here": module_runs_here(&state, m),
        }));
    }
    Ok(Json(out).into_response())
}

async fn load_errors(State(state): State<AppState>) -> Json<Vec<String>> {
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
    let m = set
        .modules
        .iter()
        .find(|m| m.id == id)
        .ok_or_else(|| error(StatusCode::NOT_FOUND, format!("no module {id:?}")))?;
    let done = done_set(&state, &headers, m)?;
    let chapters: Vec<Value> = m
        .chapters
        .iter()
        .map(|c| {
            let lessons: Vec<Value> = c
                .lessons
                .iter()
                .map(|l| {
                    json!({
                        "key": l.key,
                        "title": l.title,
                        "done": done.contains(&l.key),
                        "project": l.project,
                        "runs_here": runs_here(&state, m, l).is_ok(),
                    })
                })
                .collect();
            json!({"title": c.title, "lessons": lessons})
        })
        .collect();
    Ok(Json(json!({
        "id": m.id,
        "title": m.title,
        "runs_here": module_runs_here(&state, m),
        "chapters": chapters,
    }))
    .into_response())
}

/// Lesson markdown to HTML. Modules are not fully trusted: raw HTML is shown
/// as text, never run same-origin. An image becomes an `<img>` only when it
/// points into the module's `assets/` (served by `/module-assets/`); any other
/// image shows its alt text as plain text.
fn render(md: &str, module_id: &str) -> String {
    let opts = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(md, opts).map(|e| match e {
        Md::Html(s) | Md::InlineHtml(s) => Md::Text(s),
        e => e,
    });
    let mut out_events = Vec::new();
    while let Some(e) = events.next() {
        let Md::Start(Tag::Image { dest_url, .. }) = e else {
            out_events.push(e);
            continue;
        };
        let alt = alt_text(&mut events).text;
        out_events.push(match image_ref(&dest_url) {
            ImageRef::Asset(file) if ImageKind::from_file_name(file).is_some() => Md::Html(
                format!(
                    "<img src=\"/module-assets/{}/{}\" alt=\"{}\" loading=\"lazy\">",
                    escape_html(module_id),
                    escape_html(file),
                    escape_html(&alt)
                )
                .into(),
            ),
            _ => Md::Text(alt.into()),
        });
    }
    let mut out = String::new();
    html::push_html(&mut out, out_events.into_iter());
    out
}

async fn lesson(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let t = Target::find(&state, &id, &key)?;
    let (m, l) = (t.module(), t.lesson());
    let done = done_set(&state, &headers, m)?;
    let events = match resolve_learner(&state, &headers).map_err(internal)? {
        Some(who) => state.store.events_for(&who.id).map_err(internal)?,
        None => vec![],
    };
    // Learners never see `## Check`; the hint sits behind a button (design §3.7).
    let (shown, hint) = learner_sections(&l.body_md);
    let builds_on: Vec<Value> = l
        .builds_on
        .iter()
        .filter_map(|k| m.lesson(k))
        .map(|b| json!({"key": b.key, "title": b.title}))
        .collect();
    let c = &m.chapters[t.ci];
    let strip: Vec<Value> = c
        .lessons
        .iter()
        .map(|x| json!({"key": x.key, "done": done.contains(&x.key), "project": x.project}))
        .collect();
    // Goal names, so the goals card lists them before the first Check, and
    // which of them are stretch goals.
    let (goals, stretch): (Vec<&str>, Vec<bool>) = match &l.check {
        CheckSpec::Criteria { items } => {
            items.iter().map(|i| (i.name.as_str(), i.optional)).unzip()
        }
        CheckSpec::Answers { items } => {
            items.iter().map(|i| (i.label.as_str(), i.optional)).unzip()
        }
        _ => (vec![], vec![]),
    };
    let answer_boxes: Vec<Value> = answer_items(l)
        .unwrap_or_default()
        .iter()
        .map(|i| json!({"label": i.label, "optional": i.optional}))
        .collect();
    let local_reason = runs_here(&state, m, l).err();
    Ok(Json(json!({
        "title": l.title,
        // `false`: the page shows "Do this in the local app" and `local_reason`.
        "runs_here": local_reason.is_none(),
        "local_reason": local_reason,
        "html": render(&shown, &m.id),
        "hint_html": hint.as_deref().map(|h| render(h, &m.id)),
        "work_area": l.work_area,
        "editable": l.editable,
        "revision": l.revision,
        "run": l.run.is_some(),
        "project": l.project,
        "builds_on": builds_on,
        "chapter": {"title": c.title, "index": t.ci + 1, "lessons": strip},
        "goals": goals,
        "stretch": stretch,
        "answer_boxes": answer_boxes,
        "xp": game::potential_xp(m, l, &events),
    }))
    .into_response())
}

async fn read_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key, name)): Path<(String, String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    let (m, l) = (t.module(), t.lesson());
    if state.is_server() {
        // Until Task 7 stores work files, the server shows the starter and
        // never creates a working copy.
        refuse_unless_runs_here(&state, &t)?;
        return Ok(Json(json!({"name": name, "content": starter_file(l, &name)?})).into_response());
    }
    state.workspace.ensure(&who.id, m, l).map_err(io_error)?;
    // A permitted file with no starter does not exist yet: the learner creates it.
    let content = match state.workspace.read(&who.id, m, l, &name) {
        Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => String::new(),
        r => r.map_err(ws_error)?,
    };
    Ok(Json(json!({"name": name, "content": content})).into_response())
}

/// A lesson file as it starts: the lesson folder's copy, or empty when it has
/// none. Only files the learner may open (`answer.txt` or an editable file).
fn starter_file(l: &Lesson, name: &str) -> Result<String, ApiError> {
    if name == ANSWERS_FILE || (name != "answer.txt" && !l.editable.iter().any(|e| e == name)) {
        return Err(error(
            StatusCode::FORBIDDEN,
            format!("{name} is not an editable file"),
        ));
    }
    let path = safe_join(&l.dir, name).map_err(|e| error(StatusCode::BAD_REQUEST, e))?;
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(io_error(e)),
    }
}

#[derive(Deserialize)]
struct FileBody {
    content: String,
}

async fn write_file(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key, name)): Path<(String, String, String)>,
    Json(body): Json<FileBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    refuse_unless_runs_here(&state, &t)?;
    let (m, l) = (t.module(), t.lesson());
    if state.is_server() {
        // Until Task 7 stores work files, the server keeps nothing.
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    state.workspace.ensure(&who.id, m, l).map_err(io_error)?;
    state
        .workspace
        .write(&who.id, m, l, &name, &body.content)
        .map_err(ws_error)?;
    Ok(Json(json!({"ok": true})).into_response())
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct CheckBody {
    #[serde(default)]
    answer: Option<String>,
    /// The boxes of an `answers` lesson, in item order.
    #[serde(default)]
    answers: Option<Vec<String>>,
}

/// The boxes of an `answers` lesson; `None` for any other lesson.
fn answer_items(l: &Lesson) -> Option<&[AnswerItem]> {
    match &l.check {
        CheckSpec::Answers { items } => Some(items),
        _ => None,
    }
}

/// An answers draft from the client: never more answers than boxes.
fn checked_answers(l: &Lesson, answers: &[String]) -> Result<(), ApiError> {
    let boxes = answer_items(l).map_or(0, <[AnswerItem]>::len);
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

fn event(state: &AppState, who: &Learner, t: &Target, kind: EventKind, detail: Value) -> Event {
    Event {
        event_id: uuid::Uuid::new_v4().to_string(),
        learner_id: who.id.clone(),
        device_id: state.device_id.clone(),
        module_id: t.module().id.clone(),
        module_version: t.module().version.clone(),
        lesson_id: t.module().lesson_id(t.lesson()),
        kind,
        detail,
        at: now(),
    }
}

async fn check(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    body: Option<Json<CheckBody>>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    refuse_unless_runs_here(&state, &t)?;
    let CheckBody { answer, answers } = body.map(|Json(b)| b).unwrap_or_default();
    // `answers` belongs to answers lessons only; other lessons ignore it.
    let answers = answers.filter(|_| answer_items(t.lesson()).is_some());
    if let Some(a) = &answers {
        checked_answers(t.lesson(), a)?;
    }

    let (ws, lid) = (state.workspace.clone(), who.id.clone());
    let on_server = state.is_server();
    let (t, outcome) = tokio::task::spawn_blocking(move || {
        let run = || -> Result<CheckOutcome, ApiError> {
            let (m, l) = (t.module(), t.lesson());
            if on_server {
                // Only answer checks reach here (see `runs_on_server`), and
                // they read the request body alone: no working copy is made
                // or read, so the lesson folder stands in as the work dir.
                let answers = answers.unwrap_or_default();
                return Ok(run_in(m, l, &l.dir, answer.as_deref(), Some(&answers)));
            }
            let dir = ws.ensure(&lid, m, l).map_err(io_error)?;
            if answer_items(l).is_some() {
                // Saved first, so a reload shows what was checked. Without a
                // body the check reads the saved draft itself.
                if let Some(a) = &answers {
                    ws.write_answers(&lid, m, l, a).map_err(ws_error)?;
                }
                return Ok(run_in(m, l, &dir, None, answers.as_deref()));
            }
            let answer = match answer {
                Some(a) => {
                    ws.write(&lid, m, l, "answer.txt", &a).map_err(ws_error)?;
                    Some(a)
                }
                None => match ws.read(&lid, m, l, "answer.txt") {
                    Ok(a) => Some(a),
                    Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => None,
                    Err(e) => return Err(ws_error(e)),
                },
            };
            Ok(run_in(m, l, &dir, answer.as_deref(), None))
        };
        let outcome = run();
        (t, outcome)
    })
    .await
    .map_err(internal)?;
    let outcome = outcome?;

    let attempt = json!({"passed": outcome.passed, "failures": outcome.failures});
    state
        .store
        .append(&event(&state, &who, &t, EventKind::Attempt, attempt))
        .map_err(internal)?;
    let mut xp_awarded = 0;
    if outcome.passed {
        let passed = json!({"revision": t.lesson().revision});
        let pass = event(&state, &who, &t, EventKind::Passed, passed);
        xp_awarded = state
            .store
            .append_after(&pass, |history| {
                game::xp_for_new_pass(history, t.module(), t.lesson())
            })
            .map_err(internal)?;
    }
    let mut body = serde_json::to_value(&outcome).map_err(internal)?;
    body["xp_awarded"] = json!(xp_awarded);
    Ok(Json(body).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnswersBody {
    answers: Vec<String>,
}

/// The lesson, if it is an answers lesson; otherwise 404. A lesson that
/// can't be done in this role is a 409 first.
fn answers_lesson(state: &AppState, id: &str, key: &str) -> Result<Target, ApiError> {
    let t = Target::find(state, id, key)?;
    refuse_unless_runs_here(state, &t)?;
    if answer_items(t.lesson()).is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has no answer boxes",
        ));
    }
    Ok(t)
}

/// The learner's saved answer boxes (design §3.7): kept in the working copy's
/// `answers.toml`, so a reload never loses them. Empty before the first save.
async fn read_answers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = answers_lesson(&state, &id, &key)?;
    let (m, l) = (t.module(), t.lesson());
    if state.is_server() {
        // Until Task 7 stores drafts, the server always shows the starter:
        // every box empty.
        return Ok(Json(json!({ "answers": [], "problem": null })).into_response());
    }
    state.workspace.ensure(&who.id, m, l).map_err(io_error)?;
    // A file that can't be read is reported, so the page can say so before
    // its next save replaces it.
    let (answers, problem) = match state.workspace.read_answers(&who.id, m, l) {
        Ok(text) => match parse_answers_file(&text) {
            Ok(a) => (a, None),
            Err(e) => (vec![], Some(e.to_string())),
        },
        Err(WorkspaceError::Io(e)) if e.kind() == io::ErrorKind::NotFound => (vec![], None),
        Err(e) => return Err(ws_error(e)),
    };
    Ok(Json(json!({ "answers": answers, "problem": problem })).into_response())
}

/// Saves the answer boxes as typed; practice, so it records no progress event.
async fn write_answers(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
    Json(body): Json<AnswersBody>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = answers_lesson(&state, &id, &key)?;
    let (m, l) = (t.module(), t.lesson());
    checked_answers(l, &body.answers)?;
    if state.is_server() {
        // Until Task 7 stores drafts, the server keeps nothing.
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    state.workspace.ensure(&who.id, m, l).map_err(io_error)?;
    state
        .workspace
        .write_answers(&who.id, m, l, &body.answers)
        .map_err(ws_error)?;
    Ok(Json(json!({"ok": true})).into_response())
}

/// The learner opened the hint (design §3.9): recorded so the pass earns half XP.
async fn hint(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    refuse_unless_runs_here(&state, &t)?;
    let detail = json!({"revision": t.lesson().revision});
    state
        .store
        .append(&event(&state, &who, &t, EventKind::Hinted, detail))
        .map_err(internal)?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// The derived game state for the current learner (design §3.9).
async fn progress(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let tz = match q.get("tz") {
        None => 0,
        Some(v) => v
            .parse::<i32>()
            .ok()
            .filter(|n| (-840..=840).contains(n))
            .ok_or_else(|| {
                error(
                    StatusCode::BAD_REQUEST,
                    "tz must be whole minutes east of UTC, -840 to 840",
                )
            })?,
    };
    let events = state.store.events_for(&who.id).map_err(internal)?;
    let set = state.modules.snapshot();
    Ok(Json(game::summarise(&events, &set.modules, tz, now())).into_response())
}

/// The Run button (design §3.7): runs the lesson's `[run]` command in the
/// learner's working copy and returns its output. It is practice, not an
/// attempt, so it records no progress event.
async fn run(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    // Run executes learner code, which the server never does.
    if state.is_server() {
        return Err(local_only());
    }
    if t.lesson().run.is_none() {
        return Err(error(
            StatusCode::NOT_FOUND,
            "this lesson has nothing to run",
        ));
    }
    let ws = state.workspace.clone();
    let out = tokio::task::spawn_blocking(move || {
        let (m, l) = (t.module(), t.lesson());
        let spec = l.run.as_ref().expect("checked above");
        let dir = ws.ensure(&who.id, m, l).map_err(io_error)?;
        let mut out = with_context(m, l, &dir, None, None, |ctx| {
            run_process(&spec.cmd, spec.timeout_secs, ctx)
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
    .map_err(internal)??;
    Ok(Json(out).into_response())
}

/// The files Show answer reveals: `answer.txt` for answer lessons, else the
/// editable files. A file the solution doesn't overlay is the starter, which
/// is what the validator checks too.
fn solution_files(m: &Module, l: &Lesson) -> io::Result<Vec<Value>> {
    let sol = m
        .root
        .join("solutions")
        .join(&l.chapter_dir)
        .join(&l.lesson_dir);
    if !sol.is_dir() {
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
        WorkArea::Answer => vec!["answer.txt"],
        _ => l.editable.iter().map(String::as_str).collect(),
    };
    let mut files = Vec::new();
    for name in names {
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
    Ok(files)
}

/// Show answer (design §3.7): returns the lesson's solution read-only and
/// records a `revealed` event. The working copy is never touched.
async fn solution(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let who = learner(&state, &headers)?;
    let t = Target::find(&state, &id, &key)?;
    refuse_unless_runs_here(&state, &t)?;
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
            &who,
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
    let t = Target::find(&state, &id, &key)?;
    refuse_unless_runs_here(&state, &t)?;
    if state.is_server() {
        // The server keeps no working copy to reset (until Task 7).
        return Ok(Json(json!({"ok": true})).into_response());
    }
    state
        .workspace
        .reset(&who.id, t.module(), t.lesson())
        .map_err(io_error)?;
    Ok(Json(json!({"ok": true})).into_response())
}

/// Preview mode (design §3.7): runs the lesson's check against its shipped solution.
async fn preview_check(
    State(state): State<AppState>,
    Path((id, key)): Path<(String, String)>,
) -> ApiResult {
    let t = Target::find(&state, &id, &key)?;
    // Preview runs the lesson's check, whatever it is: never on the server.
    if state.is_server() {
        return Err(local_only());
    }
    let res = tokio::task::spawn_blocking(move || run_against_solution(t.module(), t.lesson()))
        .await
        .map_err(internal)?;
    match res {
        Ok(outcome) => Ok(Json(outcome).into_response()),
        Err(msg) => Err(error(StatusCode::NOT_FOUND, msg)),
    }
}

#[cfg(test)]
mod tests {
    use super::render;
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
                for l in m.lessons().filter(|l| !l.body_md.contains("![")) {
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
