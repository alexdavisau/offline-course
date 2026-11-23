//! Role gating (design §3.9–3.11) and the route inventory.
//!
//! Every mutating route is classified in exactly one table here. Admin,
//! facilitator and course routes are mounted only from [`admin_handlers`],
//! [`facilitator_handlers`] and [`course_handlers`], whose `(Method, path)`
//! pairs must equal [`ADMIN_ROUTES`], [`FACILITATOR_ROUTES`] and
//! [`COURSE_ROUTES`]; `tests/roles.rs` fails when a route is registered
//! without a row.

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, MethodRouter};
use axum::Router;

use super::api::internal;
use super::auth::{current_user, run_as, sign_in_first};
use super::{api, courses, error, facilitator, method_not_allowed, theme, users, AppState};
use crate::accounts::UserRole;

/// Routes that need the `admin` role in the server role.
pub const ADMIN_ROUTES: &[(Method, &str)] = &[
    (Method::PUT, "/api/themes/{name}"),
    (Method::POST, "/api/themes/active"),
    (Method::POST, "/api/themes/import"),
    (Method::PUT, "/api/themes/{name}/logo"),
    (Method::PUT, "/api/themes/{name}/fonts/{file}"),
    (Method::POST, "/api/themes/{name}/duplicate"),
    (Method::POST, "/api/themes/{name}/preview"),
    (Method::GET, "/api/themes/{name}/export"),
    // Phase 15, server role only (404 in the local app): `{approved?,
    // visibility?}` (the course visibility rule), 409 to unapprove or
    // restrict the default theme, 422 for an unknown person or group; and
    // `{app_name}`, 1 to 40 characters.
    (Method::PUT, "/api/themes/{name}/access"),
    (Method::PUT, "/api/site"),
    (Method::GET, "/api/load-errors"),
    // User management (Task 6).
    (Method::GET, "/api/admin/users"),
    (Method::POST, "/api/admin/users"),
    (Method::POST, "/api/admin/users/{id}/invite"),
    (Method::POST, "/api/admin/users/{id}/reset"),
    (Method::PATCH, "/api/admin/users/{id}"),
    // A person's devices, both kinds (Phase 17 Task 6): 404 for no such
    // user, or a device that isn't theirs.
    (Method::GET, "/api/admin/users/{id}/devices"),
    (
        Method::POST,
        "/api/admin/users/{id}/devices/{device}/revoke",
    ),
];

/// Facilitator controls (design §3.10, Plan 2d): the `facilitator` role,
/// server role only (not mounted in the local app). Events are shared by
/// every facilitator.
pub const FACILITATOR_ROUTES: &[(Method, &str)] = &[
    // Events, their settings and tables, and the lifecycle (Task 2).
    // Settings and points change only in draft or lobby (409 after).
    // Before the start the event follows the course as loaded now; opening
    // the lobby or Start is 409 when its settings no longer fit it, or the
    // module isn't loaded (final review I1). A live event closes itself a
    // day after it was last opened, started or resumed (M2).
    (Method::GET, "/api/facilitator/events"),
    (Method::POST, "/api/facilitator/events"),
    (Method::GET, "/api/facilitator/events/{id}"),
    (Method::PATCH, "/api/facilitator/events/{id}"),
    // Deletes a test event (Plan 2d.1): only a test event, only in draft
    // or once closed (409 with the reason otherwise). Its tables, roster,
    // final board and its tables' progress and files go; its log stays.
    (Method::DELETE, "/api/facilitator/events/{id}"),
    (Method::POST, "/api/facilitator/events/{id}/teams"),
    (Method::PATCH, "/api/facilitator/events/{id}/teams/{team}"),
    (Method::POST, "/api/facilitator/events/{id}/transition"),
    // The leaderboard (Task 5): in every state, with each table's
    // breakdown; 409 when the event's module can't score it. Members see
    // theirs from the reveal (`/api/event/leaderboard`), never in a test
    // event (Plan 2d.1).
    (Method::GET, "/api/facilitator/events/{id}/leaderboard"),
    // The live board (Task 7), polled with `?since=<change token>`: an
    // unchanged token answers `{unchanged: true}` without scoring. In
    // every state; 409 when the event's module can't draw it.
    (Method::GET, "/api/facilitator/events/{id}/board"),
    // Prizes (Task 6): a scoring adjustment shown only in the leaderboard
    // breakdown. Running, paused or revealed only (409 otherwise); a void
    // cancels an award of this event, once (404 unknown, 409 not an award,
    // voided or closed).
    (Method::POST, "/api/facilitator/events/{id}/awards"),
    (
        Method::POST,
        "/api/facilitator/events/{id}/awards/{award}/void",
    ),
    // The create form's module list (Task 8): the modules an event can
    // play here, with each chapter's lessons that can't be in one.
    (Method::GET, "/api/facilitator/modules"),
    // The roster (Task 3): the learner picker (enabled learners only, no
    // secrets; facilitators too for a test event, `?event=`), adding by id or pasted usernames, seating, moving,
    // unseating and removing (until the reveal).
    (Method::GET, "/api/facilitator/users"),
    (Method::POST, "/api/facilitator/events/{id}/members"),
    (Method::PATCH, "/api/facilitator/events/{id}/members/{user}"),
    (
        Method::DELETE,
        "/api/facilitator/events/{id}/members/{user}",
    ),
];

/// Course management (Plan 2e): admins and facilitators (roles are
/// separate: an admin doesn't hold `facilitator`), server role only (not
/// mounted in the local app). Importing a new course and reading need only
/// the role; changing an existing one asks `CoursePolicy::can_manage`
/// (`--facilitator-course-scope`: `all`, the default, or `own`, 403 for a
/// course someone else imported). A bundled course is read-only for
/// everyone: activate and remove are 409. Every change goes through the
/// library gate (`courses::swap`) and is audited in `cm_log`.
pub const COURSE_ROUTES: &[(Method, &str)] = &[
    // Bundled and imported courses, with their live and draft events.
    (Method::GET, "/api/manage/courses"),
    // A raw `application/zip` body (415 otherwise), 25 MB at most (413);
    // `?dry_run=true` vets and installs nothing. 202 with a job id; 409
    // while another import or the daily check runs (the slot is taken
    // before the body is read; 408 when the body takes longer than
    // `vet::BODY_DEADLINE`, 120 s, to arrive). An update of an
    // existing course needs the right to manage it (403) and activates at
    // once unless a live event uses the course (`waiting_for_event`).
    // `?visibility=<rule>` (Task 7) is a new course's rule, set before it
    // loads; 409 for an imported course whose rule differs.
    (Method::POST, "/api/manage/courses/upload"),
    // A vetting job: state, "checked N of M lessons", report.
    (Method::GET, "/api/manage/jobs/{job}"),
    // The starter module, `example-course/…`, as a zip; and the authoring
    // reference as `{html, toc}`. Both from the AUTHORING.md built in.
    (Method::GET, "/api/manage/starter.zip"),
    (Method::GET, "/api/manage/authoring"),
    // Versions with vetting results, visibility, assignments, last 50
    // `cm_log` rows (500 when a row can't be read).
    (Method::GET, "/api/manage/courses/{id}"),
    // `{version}`: update or roll back. 409 while a live event uses the
    // course (naming it) or when a closed event's final board can't be
    // kept first; 200 names the draft events that follow.
    (Method::POST, "/api/manage/courses/{id}/activate"),
    // Unloads and marks removed (versions, files and progress stay); 409
    // while a live event uses it.
    (Method::DELETE, "/api/manage/courses/{id}"),
    // Saved answers for deleted courses (Phase 17, PWA design section
    // 3.6): per course version, how many from how many people, first and
    // last made. Every admin and facilitator sees them.
    (Method::GET, "/api/manage/courses/offline-saved"),
    // "I've permanently deleted it": deletes them and marks the version, so
    // late answers for it are discarded until it is imported again.
    // Audited with the actor. 403 for a course this person may not
    // manage, 409 while the version is loaded, 404 with none saved.
    (
        Method::POST,
        "/api/manage/courses/offline-saved/{id}/{version}/purge",
    ),
    // GitHub sources (Task 5): each with its last check, its courses and
    // `secret: {set, set_at, set_by}`, never the token.
    (Method::GET, "/api/manage/sources"),
    // `{repo: "owner/name", ref?, path?}`: 201; 422 for a field that isn't
    // plain, 409 for the same repository, ref and folder twice.
    (Method::POST, "/api/manage/sources"),
    // Removes it and clears its token; 409 while a course from it isn't
    // removed.
    (Method::DELETE, "/api/manage/sources/{src}"),
    // The token as a raw text body, 1–255 bytes: write-only.
    (Method::PUT, "/api/manage/sources/{src}/secret"),
    (Method::DELETE, "/api/manage/sources/{src}/secret"),
    // Resolve, zipball (api.github.com, then codeload.github.com only, the
    // token to the first alone), then a vetting job as an upload: 202
    // with `{job, commit}`. 422 token, repository, ref or size; 429 rate
    // limited, with `reset` in Unix seconds; 502 GitHub unreachable; 409
    // while another import holds the slot (taken before the fetch). Under
    // `--facilitator-course-scope own` only whoever added the source (or
    // an admin) may import through it: it uses their token (403).
    (Method::POST, "/api/manage/sources/{src}/import"),
    // Who sees an imported course (Task 7): `{mode: all | only | except,
    // targets: [{user} or {group}]}` (groups from Task 8 Step 6; 422 for a
    // removed one). 409 for a bundled course (always visible to all) and when
    // the rule would hide it from someone with an assignment of it; 422
    // for a person with no account. Admins, facilitators and a live
    // event's members always see it. Hidden means absent: every learner
    // route answers as for an unknown id.
    (Method::PUT, "/api/manage/courses/{id}/visibility"),
    // The update check (Task 6): each course's ready version with its
    // vetting, the live events that hold it back, the versions refused
    // with their diagnostics, the last check's result and a notice that an
    // update never changes a course a live event uses.
    (Method::GET, "/api/manage/updates"),
    // Check now, in the background: 202; 409 while a check runs, 429
    // within a minute of the last one's start.
    (Method::POST, "/api/manage/updates/check"),
    // `{courses: [{course, version}, ...]}` (Update, and Update all from
    // its sheet) or `{all: true}`, else 422: 200 `{applied, skipped,
    // drafts_following}`, under one hold of the library gate; 409, with
    // nothing applied, when a named version is no longer the ready one.
    // A course a live event uses is skipped, naming it.
    (Method::POST, "/api/manage/updates/apply"),
    // Assignment (Task 8). The people picker: enabled learners as `{id,
    // username, display_name}`, nothing else (2d's roster search, E38).
    (Method::GET, "/api/manage/people"),
    // Live assignments, `?course=` for one course.
    (Method::GET, "/api/manage/assignments"),
    // `{course, chapters?, targets: [{user: id} or {group: id}], due_on?}`:
    // one per target, 201. 404 for a course that isn't loaded, 403 when
    // this person may not manage it (a bundled course has no owner:
    // admins, and facilitators under `all`), 422 for an unknown or
    // disabled person, an unknown or removed group, an unknown chapter or
    // a date that isn't real, 409 for a second live one to the same target
    // and when the course is hidden from anyone it reaches (E10, judged by
    // the rule alone: roles don't count), naming them. Removing the course
    // removes its live assignments.
    (Method::POST, "/api/manage/assignments"),
    // `{due_on?, chapters?}` (`null` clears); 404 unknown or removed, 403
    // and 422 as above.
    (Method::PATCH, "/api/manage/assignments/{a}"),
    // Sets `removed_at`; the row stays. 404 unknown or removed, 403 above.
    (Method::DELETE, "/api/manage/assignments/{a}"),
    // Per person reached: done, total, last activity, status
    // (`chapters_missing` when a scoped chapter is gone from the active
    // version), from their own identity set (a table's `team:` id never
    // counts). 409 while the course isn't loaded.
    (Method::GET, "/api/manage/assignments/{a}/progress"),
    // Standing groups (Task 8 Step 6, Alex Q3): any admin or facilitator
    // manages every group (the course scope doesn't apply). Live groups
    // with their members.
    (Method::GET, "/api/manage/groups"),
    // `{name}`: 201; 422 blank or over 80 characters, 409 a name a live
    // group has in any case (a removed group's name is free again).
    (Method::POST, "/api/manage/groups"),
    // `{name?, add?: [user id], remove?: [user id]}`; 404 unknown or
    // removed, 422 for a person with no account or a disabled one, 409 for
    // a name taken and when a member change would leave someone assigned a
    // course they can't see (E10, weighing only the courses the group
    // touches), naming them and the course.
    (Method::PATCH, "/api/manage/groups/{g}"),
    // Sets `removed_at`; 409 while a visibility rule or a live assignment
    // names it, naming the courses.
    (Method::DELETE, "/api/manage/groups/{g}"),
    // Insights (Plan 2g, Analytics_Design §3.7): facilitators see every
    // course, whatever `--facilitator-course-scope` says. Each GET slices
    // the one cached computation (5 minutes, dropped early by a course
    // change, an assignment, a group, a visibility rule, a user change
    // or a deleted test event); 500 with the fixed message when it can't
    // be computed, never an empty table. `?include_disabled=true` and
    // `?include_staff=true` count those people too; `?format=csv` is the
    // same table as CSV (UTC times, formula-guarded cells), logged in
    // `cm_log` as `insights_export` first and refused (500) when the row
    // can't be written. The Courses table, with the removed-courses note.
    (Method::GET, "/api/manage/insights/courses"),
    // A loaded course's funnel, stall points first; 404 otherwise.
    (Method::GET, "/api/manage/insights/courses/{id}"),
    // One lesson's detail: rates, bucketed failure reasons (labels only,
    // never a learner's text) and who is Stuck; 404 for a course that
    // isn't loaded or a lesson its active version doesn't have. As CSV,
    // `?part=figures|reasons|stuck` is one of its three tables (figures
    // by default, 400 for any other part).
    (
        Method::GET,
        "/api/manage/insights/courses/{id}/lessons/{key}",
    ),
    // People, `?course=` for one loaded course (404 otherwise).
    (Method::GET, "/api/manage/insights/people"),
    // Recompute now: 200 `{computed_at}`; 429 with `Retry-After` within
    // 30 s of the last refresh. Audited as `insights_refresh`.
    (Method::POST, "/api/manage/insights/refresh"),
];

/// Mutating routes open to any learner: public, or behind a session.
pub const LEARNER_MUTATIONS: &[(Method, &str)] = &[
    // The lesson routes up to `solution` are 409 on the server for a lesson
    // that doesn't run there (`check::runs_on_server`), whatever its
    // module's `requires`: answer lessons always run there; Python and SQL
    // editor lessons only on a server with a sandbox; terminal, Neovim,
    // `command` and `[run] cmd` lessons never. For a member of a live
    // event, on its module, the event gate answers first (Plan 2d): 403
    // outside the event's lessons, 423 until they are seated, 409 when
    // the event can't be read; a seated member acts as their table. Then
    // (Task 4) 409 for a lesson with an editable `.py` (P4), 403 for Show
    // answer, 423 in the lobby, while paused, on a gated lesson before the
    // reveal and on play lessons after it, and 423 for a hint the table's
    // wrong answers haven't opened yet. While the event is live, every
    // acting route is 409 when the loaded module isn't the version the
    // event plays (Task 5 fix round 1).
    (Method::PUT, "/api/lessons/{id}/{key}/files/{*name}"),
    (Method::POST, "/api/lessons/{id}/{key}/check"),
    (Method::PUT, "/api/lessons/{id}/{key}/answers"),
    (Method::POST, "/api/lessons/{id}/{key}/hint"),
    // A story lesson's path (Adventure_Design D13); 404 for any other
    // lesson, after the event gate, which treats it as a Check.
    (Method::POST, "/api/lessons/{id}/{key}/story"),
    (Method::POST, "/api/lessons/{id}/{key}/reset"),
    // 409 on the server unless the lesson runs there, its Run is `[run]
    // python` or `[run] sql` and the server has a sandbox
    // (`check::run_runs_on_server`); a lesson without a Run is 409 there
    // too (404 in the local app).
    (Method::POST, "/api/lessons/{id}/{key}/run"),
    (Method::POST, "/api/lessons/{id}/{key}/solution"),
    // 409 on the server for every lesson.
    (Method::POST, "/api/lessons/{id}/{key}/preview-check"),
    // A setup lesson's direct tool run (design section 3.4): local role
    // only, 404 on the server; 404 for a lesson without a `tool` check.
    (Method::POST, "/api/lessons/{id}/{key}/tool"),
    // Local role only: the server's learners are accounts.
    (Method::POST, "/api/learner"),
    // Server role only.
    (Method::POST, "/api/login"),
    (Method::POST, "/api/logout"),
    // Server role only, public: the link's secret travels in the body.
    (Method::POST, "/api/invite/lookup"),
    (Method::POST, "/api/invite/redeem"),
    // Per-user memory (Task 7): preferences, and dismissing a `.conflict`.
    (Method::PUT, "/api/prefs"),
    (Method::DELETE, "/api/lessons/{id}/{key}/files/{*name}"),
    // Local profiles and the local sync controls (Task 9, local role):
    // browser routes, Origin-checked, never under `/api/sync/*`.
    (Method::POST, "/api/profiles/{id}/use"),
    (Method::POST, "/api/sync-client/now"),
    (Method::POST, "/api/sync-client/pair"),
    (Method::POST, "/api/sync-client/unpair"),
    // Downloads a server module into `{data}/modules` (Task 10, local role).
    (Method::POST, "/api/sync-client/download/{id}/{version}"),
    // Trusts a downloaded module's code before it first runs (local role).
    (Method::POST, "/api/modules/{id}/{version}/trust"),
    // "Quit app": stops the local app (local role, Origin-checked).
    (Method::POST, "/api/local/quit"),
    // The pane's trust preflight; 409 on the server, like the socket.
    (Method::POST, "/api/pty/{id}/{key}/ready"),
    // Device pairing, account side (Task 8, server role, session).
    (Method::POST, "/api/account/pairing-keys"),
    (Method::POST, "/api/account/devices/{id}/revoke"),
    // A member picks their table (Plan 2d, server role, session): in a
    // `self_select` event, until it starts running; 409 otherwise.
    (Method::POST, "/api/event/team"),
    // The answers a phone made offline (Phase 17, server role, session):
    // each checked again at the course version it was made in and
    // recorded once, at the time it was made; saved for a deleted course.
    // A malformed change is refused alone; 413 over `MAX_CHANGES`.
    (Method::POST, "/api/offline/answers"),
];

/// Server-role `/api/sync/*`: device token in `Authorization`, never a cookie.
/// `pair` takes `Authorization: Pairing <key>`; the rest a device token.
pub const SYNC_ROUTES: &[(Method, &str)] = &[
    (Method::POST, "/api/sync/pair"),
    (Method::POST, "/api/sync/push"),
    (Method::GET, "/api/sync/pull"),
    (Method::POST, "/api/sync/unpair"),
    // Module download (Task 10): the list, and one version as a bundle.
    (Method::GET, "/api/sync/modules"),
    (Method::GET, "/api/sync/modules/{id}/{version}"),
];

/// 401 without a live session, 403 without `role`; otherwise the request
/// runs as the signed-in user. A no-op in the local role: one learner on
/// 127.0.0.1, who may do everything (design §3.5).
pub async fn require_role(
    role: UserRole,
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    check_roles(|u| u.has_role(role), state, req, next).await
}

/// [`require_role`] for any one of `roles`: 401 without a live session,
/// 403 without any of them; otherwise the request runs as the user.
pub async fn require_any_role(
    roles: &'static [UserRole],
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    check_roles(|u| roles.iter().any(|r| u.has_role(*r)), state, req, next).await
}

async fn check_roles(
    allowed: impl Fn(&crate::accounts::User) -> bool,
    state: AppState,
    req: Request,
    next: Next,
) -> Response {
    if !state.is_server() {
        return next.run(req).await;
    }
    match current_user(&state, req.headers()) {
        Ok(Some(user)) if allowed(&user) => run_as(user, req, next).await,
        Ok(Some(_)) => {
            error(StatusCode::FORBIDDEN, "You don't have access to this").into_response()
        }
        Ok(None) => sign_in_first().into_response(),
        Err(e) => internal(e).into_response(),
    }
}

type Handlers = Vec<(Method, &'static str, MethodRouter<AppState>)>;

/// The only place admin routes are mounted; must match [`ADMIN_ROUTES`].
fn admin_handlers() -> Handlers {
    let mut handlers = theme::admin_handlers();
    handlers.push((Method::GET, "/api/load-errors", get(api::load_errors)));
    handlers.extend(users::admin_handlers());
    handlers
}

/// The only place facilitator routes are mounted; must match
/// [`FACILITATOR_ROUTES`].
fn facilitator_handlers() -> Handlers {
    facilitator::handlers()
}

/// The only place course routes are mounted; must match [`COURSE_ROUTES`].
fn course_handlers() -> Handlers {
    courses::handlers()
}

/// Who the course routes admit.
const COURSE_ROLES: &[UserRole] = &[UserRole::Admin, UserRole::Facilitator];

/// The admin routes behind `require_role(Admin)`. Same-path public `GET`s
/// stay in the public router; this layer wraps only the admin methods.
pub fn admin_router(state: &AppState) -> Router<AppState> {
    gated(admin_handlers(), state, &[UserRole::Admin])
}

/// The facilitator routes behind `require_role(Facilitator)`. Merged only
/// in the server role.
pub fn facilitator_router(state: &AppState) -> Router<AppState> {
    gated(facilitator_handlers(), state, &[UserRole::Facilitator])
}

/// The course routes behind `require_any_role(&[Admin, Facilitator])`.
/// Merged only in the server role.
pub fn course_router(state: &AppState) -> Router<AppState> {
    gated(course_handlers(), state, COURSE_ROLES)
}

fn gated(handlers: Handlers, state: &AppState, roles: &'static [UserRole]) -> Router<AppState> {
    let mut router = Router::new();
    for (_, path, handler) in handlers {
        router = router.route(path, handler);
    }
    router
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            move |s: State<AppState>, req: Request, next: Next| {
                require_any_role(roles, s, req, next)
            },
        ))
        // `route_layer` also wraps each path's "method not allowed"
        // answer; replacing it keeps a wrong method a 405 for anyone.
        .method_not_allowed_fallback(method_not_allowed)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn pairs(handlers: Handlers) -> HashSet<(Method, &'static str)> {
        let v: Vec<_> = handlers.into_iter().map(|(m, p, _)| (m, p)).collect();
        let set: HashSet<_> = v.iter().cloned().collect();
        assert_eq!(set.len(), v.len(), "a handler is listed twice");
        set
    }

    fn table(rows: &[(Method, &'static str)]) -> HashSet<(Method, &'static str)> {
        rows.iter().cloned().collect()
    }

    #[test]
    fn admin_router_matches_table() {
        assert_eq!(pairs(admin_handlers()), table(ADMIN_ROUTES));
        assert_eq!(pairs(facilitator_handlers()), table(FACILITATOR_ROUTES));
        assert_eq!(pairs(course_handlers()), table(COURSE_ROUTES));
    }

    #[test]
    fn tables_do_not_overlap() {
        let tables = [
            ADMIN_ROUTES,
            FACILITATOR_ROUTES,
            COURSE_ROUTES,
            LEARNER_MUTATIONS,
            SYNC_ROUTES,
        ];
        let mut seen = HashSet::new();
        for row in tables.iter().flat_map(|t| t.iter()) {
            assert!(seen.insert(row.clone()), "{row:?} is in two tables");
        }
    }
}
