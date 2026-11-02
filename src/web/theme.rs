//! Theme routes: `/theme.css`, `/theme-assets/...`, `/api/theme` and the
//! `/api/themes` configurator API (list, get, preview, save, activate,
//! logo and font uploads, export and import), and on the server each
//! theme's approval and availability and the app name (Phase 15,
//! Theme_Choice_Design).
//!
//! On the server the theme a page gets is worked out here from the
//! signed-in person's choice and what they may use ([`choice`]), never
//! taken from the page; without a session it is the site default. Themes
//! someone may not use are absent for them: the list leaves them out, and
//! their details and files answer as an unknown theme's. Admins see every
//! theme. The local app keeps its one active theme for everything.

use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{DefaultBodyLimit, FromRequest, Path, Request, State};
use axum::http::{header, HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put, MethodRouter};
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::json;

use super::api::blocking;
use super::auth::{current_user, server_state};
use super::{error, ApiError, AppState};
use crate::accounts::{unix_seconds, User, UserRole};
use crate::courses::targets::{Person, Target};
use crate::server::ServerState;
use crate::theme::access::{self, Access, AccessChange, AccessError, Chooser};
use crate::theme::{
    builtin_families, contrast_warnings, render_css, valid_font_file, StoreError, Theme,
    ThemeExport, ThemeStore, MAX_FONT_BYTES, MAX_LOGO_BYTES,
};

/// theme.toml is capped at 64 KB; JSON escaping can grow it, so allow double.
const TOML_BODY_LIMIT: usize = 128 * 1024;
/// TOML, a 512 KB logo and six 1 MB fonts, base64-encoded (4/3), with slack.
const IMPORT_BODY_LIMIT: usize = 9 * 1024 * 1024;

/// Reading the active theme and the theme list needs no session: the
/// sign-in page is themed too.
pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/theme.css", get(css))
        .route("/api/theme", get(active))
        .route("/theme-assets/{name}/logo", get(logo))
        .route("/theme-assets/{name}/fonts/{file}", get(font))
        .route("/api/themes", get(list))
        .route("/api/themes/{name}", get(theme))
}

/// Changing themes: admin only in the server role, mounted from
/// `roles::admin_handlers`. Each body limit is enforced while the body
/// streams in, before it is buffered.
pub(super) fn admin_handlers() -> Vec<(Method, &'static str, MethodRouter<AppState>)> {
    let toml_limit = || DefaultBodyLimit::max(TOML_BODY_LIMIT);
    vec![
        (
            Method::PUT,
            "/api/themes/{name}",
            put(save).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/active",
            post(activate).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/import",
            post(import).layer(DefaultBodyLimit::max(IMPORT_BODY_LIMIT)),
        ),
        (
            Method::PUT,
            "/api/themes/{name}/logo",
            put(upload_logo).layer(DefaultBodyLimit::max(MAX_LOGO_BYTES)),
        ),
        (
            Method::PUT,
            "/api/themes/{name}/fonts/{file}",
            put(upload_font).layer(DefaultBodyLimit::max(MAX_FONT_BYTES)),
        ),
        (
            Method::POST,
            "/api/themes/{name}/duplicate",
            post(duplicate).layer(toml_limit()),
        ),
        (
            Method::POST,
            "/api/themes/{name}/preview",
            post(preview).layer(toml_limit()),
        ),
        (Method::GET, "/api/themes/{name}/export", get(export)),
        // Server role only (404 in the local app).
        (
            Method::PUT,
            "/api/themes/{name}/access",
            put(set_access).layer(toml_limit()),
        ),
        (Method::PUT, "/api/site", put(set_site).layer(toml_limit())),
    ]
}

// ---- who sees which theme -------------------------------------------------

/// The themes one person may use and the one they see.
pub(super) struct Choice {
    /// The theme to serve: their choice when it is eligible, else the default.
    pub theme: Theme,
    /// The site default's name.
    pub default: String,
    /// What they may use, by name: the default first ([`access::eligible`]).
    pub eligible: Vec<String>,
    /// Their saved choice, if any.
    pub chosen: Option<String>,
    /// Their saved choice isn't available to them now (the default shows).
    pub unavailable: bool,
}

fn log(state: &AppState, line: String) {
    if let Some(server) = server_state(state) {
        (server.log)(line);
    }
}

/// The themes `user` may use on the server, by name. Never the local app's.
fn eligible_on(
    server: &ServerState,
    store: &ThemeStore,
    default: &str,
    user: &User,
) -> anyhow::Result<Vec<String>> {
    let rows = server.theme_access.rows()?;
    let list = store.list();
    if user.has_role(UserRole::Admin) || user.has_role(UserRole::Facilitator) {
        return Ok(access::eligible(&list, default, &rows, Chooser::Manager));
    }
    let groups = server.theme_access.groups_of(&user.id)?;
    let person = Person {
        id: &user.id,
        groups: &groups,
    };
    Ok(access::eligible(
        &list,
        default,
        &rows,
        Chooser::Person(person),
    ))
}

/// What `user` (`None` without a session) sees. The local app, no
/// session, or a store that can't be read: the default alone (a failure
/// is logged; the default is always permitted, so it never widens).
pub(super) fn choice(state: &AppState, user: Option<&User>) -> Choice {
    let store = ThemeStore::new(&state.data_dir);
    let default = store.active();
    let only_default = |theme: Theme, chosen: Option<String>| Choice {
        default: theme.name.clone(),
        eligible: vec![theme.name.clone()],
        unavailable: chosen.as_ref().is_some_and(|c| *c != theme.name),
        chosen,
        theme,
    };
    let (Some(server), Some(user)) = (server_state(state), user) else {
        return only_default(default, None);
    };
    let chosen = match server.prefs.current(&user.id) {
        Ok(p) => p.theme,
        Err(e) => {
            log(
                state,
                format!("themes: a person's theme choice couldn't be read: {e:#}"),
            );
            None
        }
    };
    let eligible = match eligible_on(server, &store, &default.name, user) {
        Ok(e) => e,
        Err(e) => {
            log(
                state,
                format!(
                    "themes: who may use which theme couldn't be read, so the default shows: {e:#}"
                ),
            );
            return only_default(default, chosen);
        }
    };
    let (name, unavailable) = access::resolve(&eligible, &default.name, chosen.as_deref());
    let default_name = default.name.clone();
    let theme = if name == default.name {
        default
    } else {
        // Broken since the list was read: the default.
        store.get(&name).unwrap_or(default)
    };
    Choice {
        default: default_name,
        theme,
        eligible,
        chosen,
        unavailable,
    }
}

/// [`choice`] for this request's session.
pub(super) fn current_choice(state: &AppState, headers: &HeaderMap) -> Choice {
    let user = current_user(state, headers).unwrap_or_else(|e| {
        log(state, format!("themes: a session couldn't be read: {e:#}"));
        None
    });
    choice(state, user.as_ref())
}

/// Whether `user` may choose theme `name` on the server ([`choice`]).
/// Always in the local app, which doesn't use the choice.
pub(super) fn may_choose(state: &AppState, user: Option<&User>, name: &str) -> bool {
    if server_state(state).is_none() {
        return true;
    }
    choice(state, user).eligible.iter().any(|e| e == name)
}

/// The app's name: the admin's setting on the server; in the local app,
/// the one worked out from the active theme ([`ThemeStore::app_name`]).
pub(super) fn app_name(state: &AppState) -> String {
    if let Some(server) = server_state(state) {
        match server.theme_access.app_name() {
            Ok(n) => return n,
            Err(e) => log(
                state,
                format!("themes: the app name couldn't be read: {e:#}"),
            ),
        }
    }
    ThemeStore::new(&state.data_dir).app_name()
}

/// Who is asking a theme route: the local app and admins see every
/// theme; anyone else the ones they may use.
enum Asker {
    All,
    /// The names of the themes they may use ([`choice`]).
    Limited(Vec<String>),
}

fn asker(state: &AppState, headers: &HeaderMap) -> Asker {
    if server_state(state).is_none() {
        return Asker::All;
    }
    match current_user(state, headers) {
        Ok(Some(u)) if u.has_role(UserRole::Admin) => Asker::All,
        Ok(u) => Asker::Limited(choice(state, u.as_ref()).eligible),
        Err(e) => {
            log(state, format!("themes: a session couldn't be read: {e:#}"));
            Asker::Limited(choice(state, None).eligible)
        }
    }
}

impl Asker {
    fn sees(&self, name: &str) -> bool {
        match self {
            Asker::All => true,
            Asker::Limited(eligible) => eligible.iter().any(|e| e == name),
        }
    }
}

/// This person's theme as CSS ([`choice`]).
async fn css(State(s): State<AppState>, headers: HeaderMap) -> ApiResult {
    let t = blocking(move || Ok(current_choice(&s, &headers).theme)).await?;
    Ok((
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        render_css(&t),
    )
        .into_response())
}

/// One theme in the picker: its name and a few colours for a swatch.
fn picker_entry(t: &Theme) -> serde_json::Value {
    json!({
        "name": t.name,
        "display_name": t.display_name,
        "mode": t.mode,
        "swatch": {
            "ground": t.colours.ground,
            "surface": t.colours.surface,
            "accent": t.colours.accent,
            "text": t.colours.text,
        },
    })
}

/// This person's theme ([`choice`]), the app name, and for the picker the
/// themes they may use (`eligible`, the default first: the page shows a
/// picker only for two or more), their saved choice and whether it is
/// unavailable now.
async fn active(State(s): State<AppState>, headers: HeaderMap) -> ApiResult {
    blocking(move || {
        let c = current_choice(&s, &headers);
        let store = ThemeStore::new(&s.data_dir);
        let t = &c.theme;
        let logo_url = t
            .logo
            .as_ref()
            .map(|_| format!("/theme-assets/{}/logo", t.name));
        let eligible: Vec<_> = c
            .eligible
            .iter()
            .filter_map(|n| {
                if *n == t.name {
                    Some(picker_entry(t))
                } else {
                    store.get(n).ok().map(|x| picker_entry(&x))
                }
            })
            .collect();
        Ok(Json(json!({
            "name": t.name,
            "display_name": t.display_name,
            "game": t.game,
            "mode": t.mode,
            "logo_url": logo_url,
            "builtin": ThemeStore::is_builtin(&t.name),
            "app_name": app_name(&s),
            "default": c.default,
            "eligible": eligible,
            "chosen": c.chosen,
            "chosen_unavailable": c.unavailable,
        }))
        .into_response())
    })
    .await
}

fn served(bytes: std::io::Result<Vec<u8>>, content_type: &'static str) -> Response {
    match bytes {
        Ok(b) => (
            [
                (header::CONTENT_TYPE, content_type),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            b,
        )
            .into_response(),
        Err(_) => not_found(),
    }
}

pub(super) fn not_found() -> Response {
    error(StatusCode::NOT_FOUND, "no such theme asset").into_response()
}

/// A theme's logo, for whoever may use the theme (admins: any).
async fn logo(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> ApiResult {
    blocking(move || {
        if !asker(&s, &headers).sees(&name) {
            return Ok(not_found());
        }
        let store = ThemeStore::new(&s.data_dir);
        for (file, ct) in [("logo.png", "image/png"), ("logo.webp", "image/webp")] {
            if let Some(p) = store.asset_path(&name, file) {
                return Ok(served(std::fs::read(p), ct));
            }
        }
        Ok(not_found())
    })
    .await
}

/// A theme's font file, for whoever may use the theme (admins: any).
async fn font(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path((name, file)): Path<(String, String)>,
) -> ApiResult {
    if !valid_font_file(&file) {
        return Ok(not_found());
    }
    blocking(move || {
        if !asker(&s, &headers).sees(&name) {
            return Ok(not_found());
        }
        Ok(
            match ThemeStore::new(&s.data_dir).asset_path(&name, &format!("fonts/{file}")) {
                Some(p) => served(std::fs::read(p), "font/woff2"),
                None => not_found(),
            },
        )
    })
    .await
}

// ---- configurator API -----------------------------------------------------

type ApiResult = Result<Response, ApiError>;

fn store_error(e: StoreError) -> ApiError {
    let status = match &e {
        StoreError::Builtin(_) | StoreError::Exists(_) => StatusCode::CONFLICT,
        StoreError::NotFound(_) => StatusCode::NOT_FOUND,
        StoreError::Invalid(_) | StoreError::Rejected(_) => StatusCode::BAD_REQUEST,
        StoreError::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
        StoreError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    error(status, e.to_string())
}

/// A save or import that failed validation: 400 with each diagnostic.
fn invalid(diagnostics: Vec<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "error": "the theme has problems", "diagnostics": diagnostics })),
    )
        .into_response()
}

fn store_response(e: StoreError) -> Response {
    match e {
        StoreError::Invalid(d) => invalid(d),
        e => store_error(e).into_response(),
    }
}

/// A JSON body whose rejections (bad JSON, missing fields, too large) come
/// back as `{"error": ...}` like every other API error, not plain text.
struct Body<T>(T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Body<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, ApiError> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(Body(v)),
            Err(e) => Err(json_rejection(e)),
        }
    }
}

fn json_rejection(e: JsonRejection) -> ApiError {
    error(e.status(), e.body_text())
}

fn logo_url(store: &ThemeStore, name: &str) -> Option<String> {
    store
        .get(name)
        .ok()
        .and_then(|t| t.logo)
        .map(|_| format!("/theme-assets/{name}/logo"))
}

/// A theme's approval and rule as the configurator shows them: what
/// applies (the default's is fixed), on the server only.
fn access_json(state: &AppState, name: &str, builtin: bool, default: &str) -> serde_json::Value {
    let Some(server) = server_state(state) else {
        return serde_json::Value::Null;
    };
    let rows = match server.theme_access.rows() {
        Ok(r) => r,
        Err(e) => {
            log(
                state,
                format!("themes: who may use which theme couldn't be read: {e:#}"),
            );
            return serde_json::Value::Null;
        }
    };
    let a = access::effective(name, builtin, default, &rows);
    json!({
        "approved": a.approved,
        "visibility": a.visibility,
        "default": name == default,
    })
}

/// Every theme for an admin (and the local app), each with its approval
/// and rule on the server (`access`); anyone else only the themes they
/// may use, without them.
async fn list(State(s): State<AppState>, headers: HeaderMap) -> ApiResult {
    blocking(move || {
        let store = ThemeStore::new(&s.data_dir);
        let active = store.active().name;
        let who = asker(&s, &headers);
        let items: Vec<_> = store
            .list()
            .into_iter()
            .filter(|t| who.sees(&t.name))
            .map(|t| {
                let mut item = json!({
                    "name": t.name,
                    "display_name": t.display_name,
                    "builtin": t.builtin,
                    "active": t.name == active,
                    "error": t.error,
                });
                if matches!(who, Asker::All) && server_state(&s).is_some() {
                    item["access"] = access_json(&s, &t.name, t.builtin, &active);
                }
                item
            })
            .collect();
        Ok(Json(items).into_response())
    })
    .await
}

async fn theme(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> ApiResult {
    let state = s.clone();
    let who = blocking(move || Ok(asker(&state, &headers))).await?;
    if !who.sees(&name) {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("no theme called {name}"),
        ));
    }
    let store = ThemeStore::new(&s.data_dir);
    let toml = store
        .source(&name)
        .map_err(|_| error(StatusCode::NOT_FOUND, format!("no theme called {name}")))?;
    let t = match store.get(&name) {
        Ok(t) => t,
        // A broken theme still answers with its diagnostics, one per line,
        // so the configurator can show them beside the picker.
        Err(e) => {
            let diagnostics = store
                .check(&name, &toml)
                .err()
                .unwrap_or_else(|| vec![e.to_string()]);
            let body = json!({ "error": e.to_string(), "diagnostics": diagnostics });
            return Ok((StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response());
        }
    };
    let active = store.active().name;
    let builtin = ThemeStore::is_builtin(&name);
    let mut body = json!({
        "toml": toml,
        "theme": t,
        "builtin": builtin,
        "active": active == name,
        "logo_url": logo_url(&store, &name),
        "families": builtin_families(),
    });
    if matches!(who, Asker::All) && server_state(&s).is_some() {
        body["access"] = access_json(&s, &name, builtin, &active);
    }
    Ok(Json(body).into_response())
}

#[derive(Deserialize)]
struct TomlBody {
    toml: String,
}

async fn preview(
    State(s): State<AppState>,
    Path(name): Path<String>,
    Body(b): Body<TomlBody>,
) -> Response {
    let body = match ThemeStore::new(&s.data_dir).check(&name, &b.toml) {
        Ok(t) => json!({
            "ok": true,
            "diagnostics": [],
            "warnings": contrast_warnings(&t),
            "css": render_css(&t),
        }),
        Err(d) => json!({ "ok": false, "diagnostics": d, "warnings": [], "css": "" }),
    };
    Json(body).into_response()
}

/// On the server, a theme about to be created (saved new, duplicated or
/// imported) starts unapproved ([`access::ThemeAccessStore::reset`]): done
/// first, so a theme never exists approved by a row of an older one of its
/// name. Nothing for a name a theme already has: the store refuses it, or
/// it is an edit, which keeps the approval.
fn reset_if_new(state: &AppState, headers: &HeaderMap, name: &str) -> Result<(), ApiError> {
    let Some(server) = server_state(state) else {
        return Ok(());
    };
    let store = ThemeStore::new(&state.data_dir);
    if ThemeStore::is_builtin(name)
        || store.source(name).is_ok()
        || store.list().iter().any(|t| t.name == name)
        || !crate::theme::valid_name(name)
    {
        return Ok(());
    }
    let by = current_user(state, headers)
        .ok()
        .flatten()
        .map(|u| u.id)
        .unwrap_or_default();
    server
        .theme_access
        .reset(name, &by, unix_seconds(server.clock.now()))
        .map_err(super::api::internal)
}

async fn save(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Body(b): Body<TomlBody>,
) -> ApiResult {
    reset_if_new(&s, &headers, &name)?;
    Ok(match ThemeStore::new(&s.data_dir).save(&name, &b.toml) {
        Ok(t) => Json(json!({ "name": t.name, "warnings": contrast_warnings(&t) })).into_response(),
        Err(e) => store_response(e),
    })
}

#[derive(Deserialize)]
struct NameBody {
    name: String,
}

async fn activate(State(s): State<AppState>, Body(b): Body<NameBody>) -> ApiResult {
    let store = ThemeStore::new(&s.data_dir);
    if !store.list().iter().any(|t| t.name == b.name) {
        return Err(error(
            StatusCode::NOT_FOUND,
            format!("no theme called {}", b.name),
        ));
    }
    store
        .set_active(&b.name)
        .map_err(|e| error(StatusCode::BAD_REQUEST, format!("{e:#}")))?;
    Ok(Json(json!({ "name": b.name })).into_response())
}

async fn upload_logo(
    State(s): State<AppState>,
    Path(name): Path<String>,
    body: Bytes,
) -> ApiResult {
    let store = ThemeStore::new(&s.data_dir);
    store.upload_logo(&name, &body).map_err(store_error)?;
    Ok(Json(json!({ "logo_url": logo_url(&store, &name) })).into_response())
}

async fn upload_font(
    State(s): State<AppState>,
    Path((name, file)): Path<(String, String)>,
    body: Bytes,
) -> ApiResult {
    ThemeStore::new(&s.data_dir)
        .upload_font(&name, &file, &body)
        .map_err(store_error)?;
    Ok(Json(json!({ "font": format!("fonts/{file}") })).into_response())
}

async fn export(State(s): State<AppState>, Path(name): Path<String>) -> ApiResult {
    let doc = ThemeStore::new(&s.data_dir)
        .export(&name)
        .map_err(store_error)?;
    let disposition = format!("attachment; filename=\"{name}.theme.json\"");
    Ok(([(header::CONTENT_DISPOSITION, disposition)], Json(doc)).into_response())
}

async fn import(
    State(s): State<AppState>,
    headers: HeaderMap,
    Body(doc): Body<ThemeExport>,
) -> ApiResult {
    reset_if_new(&s, &headers, &doc.name)?;
    Ok(match ThemeStore::new(&s.data_dir).import(&doc) {
        Ok(t) => Json(json!({ "name": t.name })).into_response(),
        Err(e) => store_response(e),
    })
}

#[derive(Deserialize)]
struct DuplicateBody {
    new_name: String,
}

async fn duplicate(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Body(b): Body<DuplicateBody>,
) -> ApiResult {
    reset_if_new(&s, &headers, &b.new_name)?;
    Ok(
        match ThemeStore::new(&s.data_dir).duplicate(&name, &b.new_name) {
            Ok(t) => Json(json!({ "name": t.name })).into_response(),
            Err(e) => store_response(e),
        },
    )
}

// ---- approval, availability and the app name (server role) ---------------

fn server_only(state: &AppState) -> Result<&std::sync::Arc<ServerState>, ApiError> {
    server_state(state).ok_or_else(|| {
        error(
            StatusCode::NOT_FOUND,
            "Theme approval and the app name are server settings",
        )
    })
}

fn access_error(e: AccessError) -> ApiError {
    let status = match &e {
        AccessError::Default(_) => StatusCode::CONFLICT,
        AccessError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
        AccessError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    error(status, e.to_string())
}

/// The admin making a change, for `updated_by`.
fn actor(state: &AppState, headers: &HeaderMap) -> Result<User, ApiError> {
    current_user(state, headers)
        .map_err(super::api::internal)?
        .ok_or_else(super::auth::sign_in_first)
}

/// `PUT /api/themes/{name}/access` with `{approved?, visibility?}` (the
/// course visibility rule: `{mode: all}`, or `only` / `except` with
/// `targets: [{user} or {group}]`): whether a theme is approved and who
/// may use it. Admin only. 404 for an unknown theme; 409 to unapprove or
/// restrict the default; 422 for a person with no account or a group that
/// isn't live. Answers with what now applies.
async fn set_access(
    State(s): State<AppState>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Body(change): Body<AccessChange>,
) -> ApiResult {
    let server = server_only(&s)?.clone();
    let by = actor(&s, &headers)?;
    blocking(move || {
        let store = ThemeStore::new(&s.data_dir);
        let Some(t) = store.list().into_iter().find(|t| t.name == name) else {
            return Err(error(
                StatusCode::NOT_FOUND,
                format!("no theme called {name}"),
            ));
        };
        for target in change.visibility.iter().flat_map(|v| v.targets()) {
            if let Target::User(id) = target {
                match server.accounts.get(id) {
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        return Err(error(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            format!("There is no user {id}"),
                        ))
                    }
                    Err(e) => return Err(super::api::internal(e)),
                }
            }
        }
        let default = store.active().name;
        let now = unix_seconds(server.clock.now());
        let a: Access = server
            .theme_access
            .set(&name, t.builtin, name == default, &change, &by.id, now)
            .map_err(access_error)?;
        Ok(Json(json!({
            "name": name,
            "approved": a.approved,
            "visibility": a.visibility,
            "default": name == default,
        }))
        .into_response())
    })
    .await
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteBody {
    app_name: String,
}

/// `PUT /api/site` with `{app_name}`: the app's name in the header, the
/// browser title, the sign-in page and on certificates, whichever theme
/// anyone uses. Admin only; 1 to 40 characters once trimmed, plain text
/// (422 otherwise).
async fn set_site(
    State(s): State<AppState>,
    headers: HeaderMap,
    Body(b): Body<SiteBody>,
) -> ApiResult {
    let server = server_only(&s)?.clone();
    let by = actor(&s, &headers)?;
    let now = unix_seconds(server.clock.now());
    let name = blocking(move || {
        server
            .theme_access
            .set_app_name(&b.app_name, &by.id, now)
            .map_err(access_error)
    })
    .await?;
    Ok(Json(json!({ "app_name": name })).into_response())
}
