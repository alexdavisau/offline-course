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

use std::collections::{BTreeSet, HashSet};

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Value};

use super::api::{blocking, choice_items, internal, module_view, phone_window_of, render, viewer};
use super::{error, resolve_learner, ApiError, AppState};
use crate::check::CheckSpec;
use crate::courses::assign;
use crate::eventmode::gate::ModuleView;
use crate::image::{lesson_image, valid_asset_name, ImageKind};
use crate::module::{learner_sections, Lesson, Module};
use crate::offline::{offline_solution, offline_spec};
use crate::progress::{done_keys, Event, Learner};

type ApiResult = Result<axum::response::Response, ApiError>;

/// The learner routes, mounted behind the session in the server role.
pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/offline/courses", get(courses))
        .route("/api/offline/courses/{id}", get(course))
}

/// `{"courses": [{id, version, title, bytes, lessons}]}`: the visible
/// courses this learner has started (any event) or been assigned, that are
/// not event-gated for them and have at least one lesson open offline.
/// `bytes` is the bundle's size with its images; `lessons` how many it holds.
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
            let Some(b) = bundle(&state, &who, &events, m)? else {
                continue;
            };
            out.push(json!({
                "id": m.id,
                "version": m.version,
                "title": m.title,
                "bytes": b.bytes,
                "lessons": b.body["lessons"].as_array().map_or(0, Vec::len),
            }));
        }
        Ok(Json(json!({ "courses": out })).into_response())
    })
    .await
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
}

/// `m`'s bundle for `learner`, `None` when event mode is in play for them
/// (a live event they sit in, or one this binary can't read) or no lesson
/// is open offline.
fn bundle(
    state: &AppState,
    who: &Learner,
    events: &[Event],
    m: &Module,
) -> Result<Option<Bundle>, ApiError> {
    if !matches!(module_view(state, who, m), Ok(ModuleView::Own)) {
        return Ok(None);
    }
    let window = phone_window_of(state, events, m);
    if window.offline_open.is_empty() {
        return Ok(None);
    }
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
    let bytes = body.to_string().len() as u64 + image_bytes;
    Ok(Some(Bundle { body, bytes }))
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
