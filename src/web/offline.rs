//! The phone's offline bundles (PWA design sections 3.2 and 3.3):
//! `GET /api/offline/courses` lists the courses a learner can take offline,
//! `GET /api/offline/courses/{id}` is one course's bundle. Server role
//! only, behind the session.
//!
//! A bundle holds the lessons the phone can open offline, with the check as
//! JSON ([`crate::offline::offline_spec`]) and the solution, so it carries
//! answers: the ordinary lesson JSON never does. Everything a phone shows is
//! rendered here, as the lesson route renders it, so the phone never reads
//! Markdown.
//!
//! `POST /api/offline/answers` takes the answers the phone made offline
//! (design section 3.6): each is checked again against the course version
//! it was made in and recorded at the time it was made, under its own
//! change id, so sending it twice records it once. An answer for a course
//! the server no longer loads is saved ([`crate::offline::saved`]) until
//! that version is imported again ([`replay_saved`]) or is permanently
//! deleted.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::api::{
    attempt_detail, blocking, choice_items, event_time, internal, module_view, new_event,
    pass_detail, phone_window_of, render, viewer,
};
use super::prefs::game_off;
use super::{error, resolve_learner, ApiError, ApiJson, AppState};
use crate::check::exec::NoExec;
use crate::check::CheckSpec;
use crate::courses::{assign, swap};
use crate::eventmode::gate::{Gate, ModuleView};
use crate::game;
use crate::image::{lesson_image, valid_asset_name, ImageKind};
use crate::module::{is_identifier, learner_sections, parse_version, Lesson, Module};
use crate::offline::saved::{SaveOutcome, SavedAnswer};
use crate::offline::tier::checks_without_code;
use crate::offline::{offline_solution, offline_spec};
use crate::progress::{
    done_keys, event_detail, event_owner, events_in, insert_event, Event, EventKind, Learner,
};
use crate::validate::run_in_with;
use crate::work_store::DraftContent;

type ApiResult = Result<axum::response::Response, ApiError>;

/// The learner routes, mounted behind the session in the server role.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/offline/courses", get(courses))
        .route("/api/offline/courses/{id}", get(course))
        .route(
            "/api/offline/answers",
            post(answers).layer(axum::extract::DefaultBodyLimit::max(MAX_ANSWERS_BYTES)),
        )
}

/// `{"courses": [{id, version, title, finished, window, etag, bytes,
/// lessons}]}`: the visible courses this learner has started (any event)
/// or been assigned, that are not event-gated for them and have at least
/// one lesson open offline. `window` is the bundle's; `etag` fingerprints
/// the bundle (it changes whenever the bundle would); `bytes` is the
/// bundle's size with its images; `lessons` how many it holds. A
/// `finished` course (every lesson done, or its certificate earned) is
/// listed so the phone can clear it, without a bundle: `etag` null,
/// `bytes` and `lessons` 0.
async fn courses(State(state): State<AppState>, headers: HeaderMap) -> ApiResult {
    blocking(move || {
        let Some(who) = resolve_learner(&state, &headers).map_err(internal)? else {
            return Err(super::auth::sign_in_first());
        };
        let viewer = viewer(&state, &headers)?;
        let events = state.store.events_for(&who.id).map_err(internal)?;
        let assigned: HashSet<String> =
            match super::auth::current_user(&state, &headers).map_err(internal)? {
                Some(user) => assign::assigned_to(&state, &user)
                    .map_err(internal)?
                    .into_iter()
                    .map(|a| a.course)
                    .collect(),
                None => HashSet::new(),
            };
        let set = state.modules.snapshot();
        let mut out = Vec::new();
        for m in set.modules.iter().filter(|m| viewer.sees(&m.id)) {
            let started = events.iter().any(|e| e.module_id == m.id);
            if !(started || assigned.contains(&m.id)) {
                continue;
            }
            let Some(window) = offline_window(&state, &who, &events, m) else {
                continue;
            };
            if finished(&events, m) {
                out.push(json!({
                    "id": m.id,
                    "version": m.version,
                    "title": m.title,
                    "finished": true,
                    "window": window,
                    "etag": null,
                    "bytes": 0,
                    "lessons": 0,
                }));
                continue;
            }
            let window_json = json!(window);
            let key = listing_key(m, &window_json, &events);
            // The lock is let go before a build (never held across one).
            let kept = LISTING
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(&set, &key);
            let row = match kept {
                Some(row) => row,
                None => {
                    let b = build_bundle(&events, m, window);
                    let row = Summary {
                        etag: b.etag,
                        bytes: b.bytes,
                        lessons: b.body["lessons"].as_array().map_or(0, Vec::len),
                    };
                    LISTING
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .put(&set, key, row.clone());
                    row
                }
            };
            out.push(json!({
                "id": m.id,
                "version": m.version,
                "title": m.title,
                "finished": false,
                "window": window_json,
                "etag": row.etag,
                "bytes": row.bytes,
                "lessons": row.lessons,
            }));
        }
        Ok(Json(json!({ "courses": out })).into_response())
    })
    .await
}

/// What the listing shows of one course's bundle (backlog T4).
#[derive(Clone, Debug, PartialEq)]
struct Summary {
    etag: String,
    bytes: u64,
    lessons: usize,
}

/// The listing's summaries, so a sync doesn't render every course again
/// (backlog T4). A bundle is a function of the loaded course (fixed for
/// one loaded set: an import, removal or reload makes a new set), the
/// phone window and the learner's done lessons, so those are the key, and
/// a new set empties the cache. Only the summary is kept, never the body.
#[derive(Default)]
struct ListingCache {
    set: std::sync::Weak<super::ModuleSet>,
    rows: HashMap<String, Summary>,
}

/// The most summaries kept before the cache starts again.
const LISTING_CACHE_MAX: usize = 4096;

static LISTING: std::sync::LazyLock<std::sync::Mutex<ListingCache>> =
    std::sync::LazyLock::new(Default::default);

impl ListingCache {
    /// The summary for `key` in `set`, if kept. A different set empties
    /// the cache first.
    fn get(&mut self, set: &Arc<super::ModuleSet>, key: &str) -> Option<Summary> {
        self.same_set(set);
        self.rows.get(key).cloned()
    }

    fn put(&mut self, set: &Arc<super::ModuleSet>, key: String, row: Summary) {
        self.same_set(set);
        if self.rows.len() >= LISTING_CACHE_MAX {
            self.rows.clear();
        }
        self.rows.insert(key, row);
    }

    fn same_set(&mut self, set: &Arc<super::ModuleSet>) {
        if !std::ptr::eq(self.set.as_ptr(), Arc::as_ptr(set)) {
            self.set = Arc::downgrade(set);
            self.rows.clear();
        }
    }
}

/// The cache key for `m`'s bundle: its id and version, the window and the
/// done lessons (the only inputs [`build_bundle`] reads besides `m`).
fn listing_key(m: &Module, window: &Value, events: &[Event]) -> String {
    let mut done: Vec<String> = done_keys(events, m).into_iter().collect();
    done.sort();
    format!("{}\0{}\0{window}\0{}", m.id, m.version, done.join("\0"))
}

/// One course's bundle. A course this person can't see, or that is
/// event-gated for them, or has nothing open offline, answers as unknown.
async fn course(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> ApiResult {
    blocking(move || {
        let Some(who) = resolve_learner(&state, &headers).map_err(internal)? else {
            return Err(super::auth::sign_in_first());
        };
        let viewer = viewer(&state, &headers)?;
        let set = state.modules.snapshot();
        let unknown = || error(StatusCode::NOT_FOUND, format!("no module {id:?}"));
        let m = set
            .modules
            .iter()
            .find(|m| m.id == id && viewer.sees(&m.id))
            .ok_or_else(unknown)?;
        let events = state.store.events_for(&who.id).map_err(internal)?;
        let b = bundle(&state, &who, &events, m)?.ok_or_else(unknown)?;
        Ok(Json(b.body).into_response())
    })
    .await
}

struct Bundle {
    body: Value,
    bytes: u64,
    /// SHA-256 (hex) of the body, which names every asset.
    etag: String,
}

/// Whether the course is finished for this learner: every lesson done at
/// its current revision, or the certificate earned (the certificate
/// route's rule, [`crate::certificate::completed_at`]).
fn finished(events: &[Event], m: &Module) -> bool {
    done_keys(events, m).len() == m.lessons().count()
        || crate::certificate::completed_at(events, m).is_some()
}

/// `m`'s phone window for `who`, `None` when event mode is in play for
/// them (a live event they sit in, or one this binary can't read) or no
/// lesson is open offline.
fn offline_window(
    state: &AppState,
    who: &Learner,
    events: &[Event],
    m: &Module,
) -> Option<crate::offline::PhoneWindow> {
    if !matches!(module_view(state, who, m), Ok(ModuleView::Own)) {
        return None;
    }
    let window = phone_window_of(state, events, m);
    (!window.offline_open.is_empty()).then_some(window)
}

/// `m`'s bundle for `learner`, `None` as [`offline_window`].
fn bundle(
    state: &AppState,
    who: &Learner,
    events: &[Event],
    m: &Module,
) -> Result<Option<Bundle>, ApiError> {
    Ok(offline_window(state, who, events, m).map(|w| build_bundle(events, m, w)))
}

fn build_bundle(events: &[Event], m: &Module, window: crate::offline::PhoneWindow) -> Bundle {
    let done = done_keys(events, m);
    let mut lessons = Vec::new();
    let mut assets = BTreeSet::new();
    for c in &m.chapters {
        for l in c
            .lessons
            .iter()
            .filter(|l| window.offline_open.contains(&l.key))
        {
            let (shown, hint) = learner_sections(&l.body_md);
            let html = render(&shown, &m.id);
            let hint_html = hint.as_deref().map(|h| render(h, &m.id));
            let spec = offline_spec(l).map(|s| with_rendered_choice(s, l, &m.id));
            for page in [Some(&html), hint_html.as_ref()].into_iter().flatten() {
                assets_in(page, &m.id, &mut assets);
            }
            if let Some(spec) = &spec {
                assets_in(&spec.to_string(), &m.id, &mut assets);
            }
            lessons.push(json!({
                "key": l.key,
                "title": l.title,
                "chapter": c.title,
                "html": html,
                "hint_html": hint_html,
                "revision": l.revision,
                "spec": spec,
                "solution": offline_solution(m, l),
                "done": done.contains(&l.key),
            }));
        }
    }
    let revision_map: serde_json::Map<String, Value> = m
        .lessons()
        .map(|l| (l.key.clone(), json!(l.revision)))
        .collect();
    let image_bytes: u64 = assets
        .iter()
        .filter_map(|a| a.rsplit('/').next())
        .filter_map(|file| lesson_image(&m.root, file).ok())
        .filter_map(|(path, _)| std::fs::metadata(path).ok())
        .map(|md| md.len())
        .sum();
    let body = json!({
        "id": m.id,
        "version": m.version,
        "title": m.title,
        "revision_map": revision_map,
        "window": window,
        "lessons": lessons,
        "assets": assets,
    });
    let text = body.to_string();
    let bytes = text.len() as u64 + image_bytes;
    let etag = Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Bundle { body, bytes, etag }
}

/// A choice spec with what the phone shows rendered by the server, so it
/// never reads Markdown: each question's `question_html` and each option's
/// `text_html` (the lesson route's [`choice_items`]), and `why_html` for its
/// `why` (as the choice check route renders it).
fn with_rendered_choice(mut spec: Value, l: &Lesson, module_id: &str) -> Value {
    let CheckSpec::Choice { items } = &l.check else {
        return spec;
    };
    let shown = choice_items(items, module_id);
    let items = spec.get_mut("items").and_then(Value::as_array_mut);
    for (i, item) in items.into_iter().flatten().enumerate() {
        item["question_html"] = shown[i]["question_html"].clone();
        let options = item.get_mut("options").and_then(Value::as_array_mut);
        for (n, o) in options.into_iter().flatten().enumerate() {
            o["text_html"] = shown[i]["options"][n]["text_html"].clone();
            let html = o["why"].as_str().map(|w| render(w, module_id));
            o["why_html"] = json!(html);
        }
    }
    spec
}

/// Adds each module-assets path (`/module-assets/<module>/<file>`) that `text` points at.
fn assets_in(text: &str, module_id: &str, out: &mut BTreeSet<String>) {
    let prefix = format!("/module-assets/{}/", module_id);
    let mut rest = text;
    while let Some(at) = rest.find(&prefix) {
        let tail = &rest[at + prefix.len()..];
        let end = tail
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')))
            .unwrap_or(tail.len());
        // Only a real image name: prose may mention the path.
        let name = &tail[..end];
        if valid_asset_name(name) && ImageKind::from_file_name(name).is_some() {
            out.insert(format!("{prefix}{name}"));
        }
        rest = tail;
    }
}

// ---------- the answers upload ----------

/// The phone's batch budget (Task 9's sync batches against these): at
/// most [`MAX_CHANGES`] changes and [`MAX_ANSWERS_BYTES`] of request body
/// per upload, each change's answer at most [`MAX_GIVEN_BYTES`]. A full
/// batch of the largest answers fits the byte budget even with every
/// character JSON-escaped, so a phone batching by count alone never hits
/// 413; one batching by bytes sends more small answers at once.
pub const MAX_CHANGES: usize = 100;
/// The largest upload body, as a sync push's (`MAX_PUSH_BYTES`): 413 over it.
pub const MAX_ANSWERS_BYTES: usize = 16 * 1024 * 1024;
/// The most text one change's answer holds, all boxes together.
pub const MAX_GIVEN_BYTES: usize = 16 * 1024;
/// The longest change id: the phone's own unique id for one answer.
const MAX_CHANGE_ID: usize = 128;
// A full batch of the largest answers fits the body limit, every
// character JSON-escaped (`\u00XX`, six bytes) plus each change's fields.
const _: () = assert!(MAX_CHANGES * (6 * MAX_GIVEN_BYTES + 1024) <= MAX_ANSWERS_BYTES);
/// The most boxes one change holds.
const MAX_GIVEN_ITEMS: usize = 100;
/// A phone clock before this (2020-01-01) is wrong: the answer is
/// recorded at the server's time instead.
const EARLIEST_AT: i64 = 1_577_836_800;
/// How far ahead of the server a phone clock may be and still be believed.
const AHEAD_SECS: i64 = 300;

/// Fields a newer phone adds are ignored, never a reason to refuse an
/// answer.
#[derive(Deserialize)]
struct AnswersBody {
    /// Read one by one, so a malformed change is refused alone.
    changes: Vec<Value>,
}

/// One answer the phone made offline.
#[derive(Deserialize)]
struct Change {
    change_id: String,
    module_id: String,
    module_version: String,
    lesson_key: String,
    /// The lesson revision the phone showed.
    revision: u32,
    given: Given,
    /// The phone's own verdict, used only when the server can't check.
    phone_passed: bool,
    /// When it was made, by the phone's clock (Unix seconds).
    at: i64,
}

/// What the person gave: one answer, or one per box or question.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
enum Given {
    One(String),
    Many(Vec<String>),
}

impl Given {
    fn blank(&self) -> bool {
        match self {
            Given::One(a) => a.trim().is_empty(),
            Given::Many(a) => a.iter().all(|x| x.trim().is_empty()),
        }
    }

    fn bytes(&self) -> usize {
        match self {
            Given::One(a) => a.len(),
            Given::Many(a) => a.iter().map(String::len).sum(),
        }
    }
}

/// What became of one change.
#[derive(Debug)]
enum Status {
    /// Checked (or, its version gone, taken on the phone's word) and
    /// recorded; `xp` when the server checked it.
    Recorded {
        passed: bool,
        xp: Option<u32>,
    },
    /// Already recorded: sent before.
    Duplicate,
    /// Its course is deleted: kept on the server (`new` the first time).
    SavedDeleted {
        new: bool,
    },
    /// Its course version was permanently deleted: dropped.
    Discarded,
    Refused(String),
}

impl Status {
    fn json(&self, change_id: Option<&str>, game: bool) -> Value {
        let (status, reason) = match self {
            Status::Recorded { .. } => ("recorded", None),
            Status::Duplicate => ("duplicate", None),
            Status::SavedDeleted { .. } => ("saved_deleted", None),
            Status::Discarded => ("discarded", None),
            Status::Refused(why) => ("refused", Some(why.as_str())),
        };
        let mut v = json!({ "change_id": change_id, "status": status });
        if let Some(why) = reason {
            v["reason"] = json!(why);
        }
        if let Status::Recorded { passed, xp } = self {
            v["passed"] = json!(passed);
            if let (true, Some(xp)) = (game, xp) {
                v["xp_awarded"] = json!(xp);
            }
        }
        v
    }
}

/// Why a change id isn't this person's to use.
const TAKEN: &str = "This change id belongs to someone else's answer";
/// Why an answer for a course version this server never had is refused
/// (fix round 1, ruling (a)): so junk never reaches the admin notice.
const UNKNOWN_VERSION: &str = "unknown course version";

/// `POST /api/offline/answers` with `{changes: [{change_id, module_id,
/// module_version, lesson_key, revision, given, phone_passed, at}]}`:
/// `{results: [{change_id, status, reason?, passed?, xp_awarded?}]}`, one
/// per change in order. `status` is `recorded`, `duplicate` (sent
/// before), `saved_deleted` (its course is deleted: saved here),
/// `discarded` (that version was permanently deleted) or `refused` (with
/// the reason; the phone keeps it and shows it). A store failure is a 500
/// for the whole upload: what was recorded before it is recorded once
/// when the phone sends them all again, and the answers saved before it
/// are still audited.
async fn answers(
    State(state): State<AppState>,
    headers: HeaderMap,
    ApiJson(body): ApiJson<AnswersBody>,
) -> ApiResult {
    blocking(move || {
        let Some(who) = resolve_learner(&state, &headers).map_err(internal)? else {
            return Err(super::auth::sign_in_first());
        };
        if body.changes.len() > MAX_CHANGES {
            return Err(error(
                StatusCode::PAYLOAD_TOO_LARGE,
                format!("Send at most {MAX_CHANGES} answers at a time"),
            ));
        }
        let game = !game_off(&state, &who)?;
        let viewer = viewer(&state, &headers)?;
        let mut versions = Versions::default();
        let mut saved: HashMap<(String, String), usize> = HashMap::new();
        let mut results = Vec::with_capacity(body.changes.len());
        let mut failed = None;
        for raw in body.changes {
            let id = raw
                .get("change_id")
                .and_then(Value::as_str)
                .map(str::to_string);
            // Whether the change's course is still loaded and shown to this
            // learner: a duplicate for one deleted or hidden since carries
            // no outcome, since the phone is about to drop it (no "Open the
            // lesson to try again").
            let mut course_here = false;
            let status = match parse_change(raw) {
                Err(why) => Status::Refused(why),
                Ok(c) => match take(&state, &who.id, &c, &mut versions) {
                    Ok(status) => {
                        if let Status::SavedDeleted { new: true } = &status {
                            *saved
                                .entry((c.module_id.clone(), c.module_version.clone()))
                                .or_default() += 1;
                        }
                        course_here = state
                            .modules
                            .snapshot()
                            .modules
                            .iter()
                            .any(|m| m.id == c.module_id && viewer.sees(&m.id));
                        status
                    }
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                },
            };
            let mut result = status.json(id.as_deref(), game);
            if let (Status::Duplicate, Some(id), true) = (&status, id.as_deref(), course_here) {
                // A resend after a lost reply: the outcome stored the first
                // time, so the phone still keeps a pass or shows a server
                // fail (M8, M10).
                let detail = state.store.write(|conn| event_detail(conn, id, &who.id));
                match detail {
                    Ok(Some(d)) if d["passed"].is_boolean() => {
                        result["passed"] = d["passed"].clone()
                    }
                    Ok(_) => {}
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                }
            }
            results.push(result);
        }
        // Before any failure is answered: those rows are kept.
        after_saving(&state, &who.id, saved);
        if let Some(e) = failed {
            return Err(internal(e));
        }
        Ok(Json(json!({ "results": results })).into_response())
    })
    .await
}

/// The audit line for answers saved for a deleted course (design section
/// 3.6), per course version; and a version imported again meanwhile
/// (after this upload looked) records them now.
fn after_saving(state: &AppState, user_id: &str, saved: HashMap<(String, String), usize>) {
    let Some(server) = state.server.as_deref() else {
        return;
    };
    for ((id, version), n) in saved {
        (server.log)(format!(
            "courses: offline answers saved for {id:?} {version}: {n} from user {user_id}"
        ));
        if is_loaded(state, &id, &version) {
            replay_logged(state, &id, &version);
        }
    }
}

/// A change from the phone, or why it can't be one.
fn parse_change(raw: Value) -> Result<Change, String> {
    let c: Change =
        serde_json::from_value(raw).map_err(|e| format!("This answer can't be read: {e}"))?;
    let id_ok = !c.change_id.is_empty()
        && c.change_id.len() <= MAX_CHANGE_ID
        && c.change_id
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_');
    if !id_ok {
        return Err(format!(
            "change_id must be 1 to {MAX_CHANGE_ID} letters, digits, `-` or `_`"
        ));
    }
    if !is_identifier(&c.module_id) {
        return Err(format!("{:?} isn't a course id", c.module_id));
    }
    if parse_version(&c.module_version).is_none() {
        return Err(format!(
            "{:?} isn't a course version (MAJOR.MINOR.PATCH)",
            c.module_version
        ));
    }
    if !is_identifier(&c.lesson_key) {
        return Err(format!("{:?} isn't a lesson key", c.lesson_key));
    }
    if let Given::Many(items) = &c.given {
        if items.len() > MAX_GIVEN_ITEMS {
            return Err(format!("An answer has at most {MAX_GIVEN_ITEMS} boxes"));
        }
    }
    if c.given.bytes() > MAX_GIVEN_BYTES {
        return Err(format!(
            "An answer is at most {} KB",
            MAX_GIVEN_BYTES / 1024
        ));
    }
    Ok(c)
}

/// The kept versions one upload has loaded, by id and version: each is
/// read from disk once however many answers name it.
#[derive(Default)]
struct Versions {
    by_version: HashMap<(String, String), Option<Arc<Module>>>,
}

impl Versions {
    /// `id` at `version` from `{data}/courses`, or `None` when it isn't
    /// kept (or doesn't load, which is logged).
    fn get(&mut self, state: &AppState, id: &str, version: &str) -> Option<Arc<Module>> {
        let key = (id.to_string(), version.to_string());
        self.by_version
            .entry(key)
            .or_insert_with(|| kept_version(state, id, version))
            .clone()
    }
}

fn kept_version(state: &AppState, id: &str, version: &str) -> Option<Arc<Module>> {
    let store = swap::course_store(state)?;
    match store.load_version(id, version) {
        Ok(m) => m.map(Arc::new),
        Err(e) => {
            if let Some(server) = state.server.as_deref() {
                (server.log)(format!(
                    "courses: the kept version {id} {version} couldn't be read for an offline answer: {e:#}"
                ));
            }
            None
        }
    }
}

/// One change for learner `learner_id`: recorded, already recorded,
/// saved for a deleted course, discarded or refused.
fn take(
    state: &AppState,
    learner_id: &str,
    c: &Change,
    versions: &mut Versions,
) -> anyhow::Result<Status> {
    // Recorded before, perhaps before its course was deleted.
    let sent_before = match state.store.write(|conn| event_owner(conn, &c.change_id))? {
        Some(owner) if owner == learner_id => true,
        Some(_) => return Ok(Status::Refused(TAKEN.into())),
        None => false,
    };
    let set = state.modules.snapshot();
    // Whoever may see it now: an answer made while they could is theirs.
    let Some(loaded) = set.modules.iter().find(|m| m.id == c.module_id) else {
        if sent_before {
            return Ok(Status::Duplicate);
        }
        if !version_known(state, &c.module_id, &c.module_version)? {
            return Ok(Status::Refused(UNKNOWN_VERSION.into()));
        }
        return save_deleted(state, learner_id, c);
    };
    let when = phone_time(state, c.at);
    let kept;
    let at_version = if loaded.version == c.module_version {
        Some(loaded)
    } else {
        kept = versions.get(state, &c.module_id, &c.module_version);
        kept.as_deref()
    };
    let status = match at_version {
        Some(m) => match m.lesson(&c.lesson_key) {
            Some(l) => record_checked(state, learner_id, m, l, &c.change_id, &c.given, when)?,
            None => Status::Refused(format!(
                "{} {} has no lesson {}",
                c.module_id, c.module_version, c.lesson_key
            )),
        },
        None if sent_before => Status::Duplicate,
        // Ruling (a): only a version this server had (or any version of a
        // `--modules` course, which keeps none).
        None if !version_known(state, &c.module_id, &c.module_version)? => {
            Status::Refused(UNKNOWN_VERSION.into())
        }
        // Claude's call (design section 3.6): the course is here but not
        // that version, so the phone's own verdict is recorded for it,
        // checked against the version loaded (M4).
        None => record_phone_verdict(state, learner_id, loaded, c, when)?,
    };
    // A change recorded before is never refused afterwards.
    Ok(match status {
        Status::Refused(_) if sent_before => Status::Duplicate,
        s => s,
    })
}

/// Whether `id` at `version` is a course version this server had: a
/// `cm_versions` row (installed, kept or not, the course removed or not),
/// or any version of a course its `--modules` folder claims, which keeps
/// no versions.
fn version_known(state: &AppState, id: &str, version: &str) -> anyhow::Result<bool> {
    if let Some(store) = swap::course_store(state) {
        if store.has_version(id, version)? {
            return Ok(true);
        }
    }
    Ok(match state.modules.source() {
        Some(super::LibrarySource::Server { modules_dir, .. }) => {
            crate::module::bundled_ids(modules_dir.as_deref()).contains(id)
        }
        _ => false,
    })
}

/// When a change happened: the phone's time, unless the phone's clock is
/// plainly wrong (before 2020, or more than five minutes ahead of the
/// server's), when it is the server's time now.
fn phone_time(state: &AppState, at: i64) -> i64 {
    let now = event_time(state);
    if !(EARLIEST_AT..=now + AHEAD_SECS).contains(&at) {
        now
    } else {
        at
    }
}

/// Checks `given` against lesson `l` of `m` (the version it was made in)
/// as the check route does, and records the attempt and any pass for
/// `learner_id` at `when`, under `change_id` and `<change_id>:passed`,
/// both in one transaction; then saves what was given as the check route
/// saves a draft. Only a lesson checked without running code is taken.
fn record_checked(
    state: &AppState,
    learner_id: &str,
    m: &Module,
    l: &Lesson,
    change_id: &str,
    given: &Given,
    when: i64,
) -> anyhow::Result<Status> {
    // Any lesson checked without running code, not only today's offline
    // tier: a later, narrower regex scanner mustn't strand answers made
    // under an earlier one.
    if !checks_without_code(l) {
        return Ok(Status::Refused(format!(
            "{} {} lesson {} isn't one a phone checks offline",
            m.id, m.version, l.key
        )));
    }
    let (answer, answers, draft) = match (given, l.check.stores_answers()) {
        (Given::One(a), false) => (Some(a.as_str()), None, DraftContent::Answer(a.clone())),
        (Given::Many(a), true) => {
            let boxes = l.check.answer_labels().map_or(0, |labels| labels.len());
            if a.len() > boxes {
                return Ok(Status::Refused(format!(
                    "this lesson has {boxes} answer boxes, not {}",
                    a.len()
                )));
            }
            (None, Some(a.as_slice()), DraftContent::Answers(a.clone()))
        }
        (Given::One(_), true) => {
            return Ok(Status::Refused(
                "this lesson takes one answer per box, as a list".into(),
            ))
        }
        (Given::Many(_), false) => {
            return Ok(Status::Refused("this lesson takes one answer".into()))
        }
    };
    // An offline lesson's check runs no code: nothing to execute with.
    let mut outcome = run_in_with(m, l, &l.dir, answer, answers, &NoExec);
    let g = Gate::own(learner_id);
    let lesson_id = m.lesson_id(l);
    let mut detail = attempt_detail(&outcome, l, given.blank(), false);
    detail["failures"] = json!(std::mem::take(&mut outcome.failures));
    detail["offline"] = json!(true);
    let mut attempt = new_event(
        state,
        &g,
        &m.id,
        &m.version,
        lesson_id.clone(),
        EventKind::Attempt,
        detail,
    );
    attempt.event_id = change_id.to_string();
    attempt.at = when;
    let pass = outcome.passed.then(|| {
        let mut p = new_event(
            state,
            &g,
            &m.id,
            &m.version,
            lesson_id,
            EventKind::Passed,
            pass_detail(l),
        );
        p.event_id = format!("{change_id}:passed");
        p.at = when;
        p
    });
    let written = write_once(state, learner_id, &attempt, pass.as_ref(), |history| {
        game::xp_for_new_pass(history, m, l)
    })?;
    let status = match written {
        Ok(Some(xp)) => Status::Recorded {
            passed: outcome.passed,
            xp: Some(xp),
        },
        // Saved again below: the first time may have stopped between the
        // events and the draft (M4).
        Ok(None) => Status::Duplicate,
        Err(refused) => return Ok(refused),
    };
    // Ruling (b): the boxes replace the draft only when they were made at
    // or after its last change, and carry that time.
    match state
        .work
        .save_draft_made_at(learner_id, m, l, &draft, when, &state.device_id)
    {
        Ok(_) => {}
        // The pass stands; only the boxes shown next time are missing.
        Err(e) => {
            if let Some(server) = state.server.as_deref() {
                (server.log)(format!(
                    "offline: the answer to {} {} {} wasn't kept as a draft: {e}",
                    m.id, m.version, l.key
                ));
            }
        }
    }
    Ok(status)
}

/// Records the phone's own verdict on `c`, whose version this server
/// doesn't keep: the attempt, and a pass when the phone said passed. The
/// lesson must be in `loaded` (the version this server has) and be one
/// checked without code, and the revision recorded is the phone's, capped
/// at `loaded`'s.
fn record_phone_verdict(
    state: &AppState,
    learner_id: &str,
    loaded: &Module,
    c: &Change,
    when: i64,
) -> anyhow::Result<Status> {
    let Some(l) = loaded.lesson(&c.lesson_key) else {
        return Ok(Status::Refused(format!(
            "{} has no lesson {}",
            c.module_id, c.lesson_key
        )));
    };
    if !checks_without_code(l) {
        return Ok(Status::Refused(format!(
            "{} lesson {} isn't one a phone checks offline",
            c.module_id, c.lesson_key
        )));
    }
    // The revision the phone answered, but never newer than the loaded
    // lesson's: an older one shows the question has changed since.
    let revision = c.revision.min(l.revision);
    let g = Gate::own(learner_id);
    let lesson_id = format!("{}/{}", c.module_id, c.lesson_key);
    let detail = json!({
        "passed": c.phone_passed,
        "blank": c.given.blank(),
        "fault": false,
        "revision": revision,
        "failures": [],
        "offline": true,
        "phone_verdict": true,
    });
    let mut attempt = new_event(
        state,
        &g,
        &c.module_id,
        &c.module_version,
        lesson_id.clone(),
        EventKind::Attempt,
        detail,
    );
    attempt.event_id = c.change_id.clone();
    attempt.at = when;
    let pass = c.phone_passed.then(|| {
        let mut p = new_event(
            state,
            &g,
            &c.module_id,
            &c.module_version,
            lesson_id,
            EventKind::Passed,
            json!({"revision": revision}),
        );
        p.event_id = format!("{}:passed", c.change_id);
        p.at = when;
        p
    });
    Ok(
        match write_once(state, learner_id, &attempt, pass.as_ref(), |_| 0)? {
            Ok(Some(_)) => Status::Recorded {
                passed: c.phone_passed,
                xp: None,
            },
            Ok(None) => Status::Duplicate,
            Err(refused) => refused,
        },
    )
}

/// Writes `attempt` and `pass` in one IMMEDIATE transaction unless
/// `attempt`'s id is already stored: `Ok(Some(xp))` when written, with
/// `xp` from `decide` on the learner's history before them;
/// `Ok(None)` when this learner already has it; `Err(TAKEN)` (as the
/// inner result) when someone else's event holds the id.
fn write_once(
    state: &AppState,
    learner_id: &str,
    attempt: &Event,
    pass: Option<&Event>,
    decide: impl FnOnce(&[Event]) -> u32,
) -> anyhow::Result<Result<Option<u32>, Status>> {
    state.store.write(|conn| {
        match event_owner(conn, &attempt.event_id)? {
            Some(owner) if owner == learner_id => return Ok(Ok(None)),
            Some(_) => return Ok(Err(Status::Refused(TAKEN.into()))),
            None => {}
        }
        let xp = match pass {
            Some(_) => decide(&events_in(conn, learner_id)?),
            None => 0,
        };
        insert_event(conn, attempt)?;
        if let Some(p) = pass {
            insert_event(conn, p)?;
        }
        Ok(Ok(Some(xp)))
    })
}

/// Keeps `c`, for a course the server doesn't load, as a saved answer;
/// discarded when that version was permanently deleted.
fn save_deleted(state: &AppState, learner_id: &str, c: &Change) -> anyhow::Result<Status> {
    let Some(server) = state.server.as_deref() else {
        return Ok(Status::Refused(format!("no course {}", c.module_id)));
    };
    let row = SavedAnswer {
        change_id: c.change_id.clone(),
        user_id: learner_id.to_string(),
        module_id: c.module_id.clone(),
        module_version: c.module_version.clone(),
        lesson_key: c.lesson_key.clone(),
        revision: c.revision,
        given: serde_json::to_value(&c.given)?,
        phone_passed: c.phone_passed,
        at: phone_time(state, c.at),
        received_at: event_time(state),
    };
    // A mark from before this version was last installed or activated
    // is stale (fix round 1, I1): it never discards.
    let since = match swap::course_store(state) {
        Some(store) => store.version_since(&c.module_id, &c.module_version)?,
        None => None,
    };
    Ok(match server.offline_saved.save(&row, since)? {
        SaveOutcome::New => Status::SavedDeleted { new: true },
        SaveOutcome::Already => Status::SavedDeleted { new: false },
        SaveOutcome::Discarded => Status::Discarded,
        SaveOutcome::Taken => Status::Refused(TAKEN.into()),
    })
}

// ---------- saved answers, imported again ----------

/// Records the saved answers for `module_id` at `version` (design section
/// 3.6), called once that version is imported again or activated: each
/// is checked against it and recorded as a pass as normal, at the time it
/// was made, then deleted. The version's permanently deleted mark goes
/// first, under the store's mark hold, so a purge can't interleave. An
/// answer that can't be recorded stays saved and is logged; one failing
/// never stops the rest (M2). How many were recorded (not counting ones
/// already recorded); the first failure, after all were tried.
pub fn replay_saved(state: &AppState, module_id: &str, version: &str) -> anyhow::Result<usize> {
    let Some(server) = state.server.as_deref() else {
        return Ok(0);
    };
    let saved = &server.offline_saved;
    let hold = saved.hold_marks();
    let mut first_error: Option<anyhow::Error> = None;
    match saved.clear_purge(&hold, module_id, version) {
        Ok(true) => (server.log)(format!(
            "courses: {module_id:?} {version} was imported again, so its offline answers are kept again"
        )),
        Ok(false) => {}
        // Not swallowed: returned below. The mark is older than this
        // import, so it discards nothing meanwhile (I1).
        Err(e) => first_error = Some(e.context("the permanently deleted mark wasn't cleared")),
    }
    let rows = saved.answers_for(module_id, version)?;
    if rows.is_empty() {
        return first_error.map_or(Ok(0), Err);
    }
    let loaded = {
        let set = state.modules.snapshot();
        set.modules
            .iter()
            .find(|m| m.id == module_id && m.version == version)
            .cloned()
            .map(Arc::new)
    };
    let Some(m) = loaded.or_else(|| kept_version(state, module_id, version)) else {
        return first_error.map_or(Ok(0), Err);
    };
    let (mut recorded, mut kept) = (0, 0);
    for row in rows {
        let status = match (
            m.lesson(&row.lesson_key),
            serde_json::from_value::<Given>(row.given.clone()),
        ) {
            (Some(l), Ok(given)) => {
                record_checked(state, &row.user_id, &m, l, &row.change_id, &given, row.at)
            }
            (None, _) => Ok(Status::Refused(format!("no lesson {}", row.lesson_key))),
            (_, Err(e)) => Ok(Status::Refused(format!(
                "the saved answer doesn't read: {e}"
            ))),
        };
        let done = match status {
            Ok(Status::Recorded { .. }) => {
                recorded += 1;
                true
            }
            Ok(Status::Duplicate) => true,
            Ok(other) => {
                kept += 1;
                (server.log)(format!(
                    "courses: the offline answer {} for {module_id:?} {version} stays saved: {other:?}",
                    row.change_id
                ));
                false
            }
            Err(e) => {
                kept += 1;
                (server.log)(format!(
                    "courses: the offline answer {} for {module_id:?} {version} stays saved: {e:#}",
                    row.change_id
                ));
                first_error.get_or_insert(e);
                false
            }
        };
        if done {
            if let Err(e) = saved.forget(&row.change_id) {
                first_error.get_or_insert(e);
            }
        }
    }
    drop(hold);
    (server.log)(format!(
        "courses: offline answers recorded for {module_id:?} {version}: {recorded} ({kept} still saved)"
    ));
    first_error.map_or(Ok(recorded), Err)
}

/// [`replay_saved`], logging a failure: a course change has already
/// committed, so the answers wait for the next import, activation or
/// start.
pub fn replay_logged(state: &AppState, module_id: &str, version: &str) {
    if let Err(e) = replay_saved(state, module_id, version) {
        if let Some(server) = state.server.as_deref() {
            (server.log)(format!(
                "courses: the offline answers for {module_id:?} {version} weren't all recorded: {e:#}"
            ));
        }
    }
}

/// On start (M2): records the saved answers for every version that is
/// loaded, which a stop between a course change and its replay left.
pub fn replay_loaded(state: &AppState) {
    let Some(server) = state.server.as_deref() else {
        return;
    };
    let rows = match server.offline_saved.summary() {
        Ok(rows) => rows,
        Err(e) => {
            (server.log)(format!(
                "courses: the saved offline answers couldn't be read: {e:#}"
            ));
            return;
        }
    };
    for r in rows {
        if is_loaded(state, &r.module_id, &r.module_version) {
            replay_logged(state, &r.module_id, &r.module_version);
        }
    }
}

/// Whether the library loads `id` at `version` now.
pub(super) fn is_loaded(state: &AppState, id: &str, version: &str) -> bool {
    state
        .modules
        .snapshot()
        .modules
        .iter()
        .any(|m| m.id == id && m.version == version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(etag: &str) -> Summary {
        Summary {
            etag: etag.into(),
            bytes: 1,
            lessons: 1,
        }
    }

    fn new_set() -> Arc<super::super::ModuleSet> {
        Arc::new(super::super::ModuleSet {
            modules: vec![],
            load_errors: vec![],
        })
    }

    /// Backlog T4: kept for the same loaded set and key; a new set (an
    /// import or reload) or a different key misses.
    #[test]
    fn listing_cache_keeps_per_set_and_key() {
        let mut c = ListingCache::default();
        let a = new_set();
        assert_eq!(c.get(&a, "k"), None);
        c.put(&a, "k".into(), row("e1"));
        assert_eq!(c.get(&a, "k"), Some(row("e1")));
        assert_eq!(c.get(&a, "other"), None);
        let b = new_set();
        assert_eq!(c.get(&b, "k"), None, "a new set starts again");
        assert_eq!(c.get(&a, "k"), None, "and the old set's rows are gone");
    }

    #[test]
    fn listing_cache_is_bounded() {
        let mut c = ListingCache::default();
        let a = new_set();
        for n in 0..LISTING_CACHE_MAX {
            c.put(&a, n.to_string(), row("e"));
        }
        assert_eq!(c.rows.len(), LISTING_CACHE_MAX);
        c.put(&a, "one more".into(), row("e"));
        assert_eq!(c.rows.len(), 1);
    }
}
