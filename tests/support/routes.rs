//! The route inventory (Plan 2a, issue #4), shared by the tests that
//! iterate every route (`tests/roles.rs`; Plan 2e Task 7's visibility
//! tests, E14). Moved here from `tests/roles.rs` in Plan 2e Task 4.
#![allow(dead_code)]

use axum::http::Method;

/// Every route either role registers, by method. Hand-maintained: the
/// inventory test fails when a source file registers a path missing here,
/// when the real routers answer a method missing here, or when a row here
/// is answered by neither role.
pub const ALL_ROUTES: &[(Method, &str)] = &[
    // Public in both roles.
    (Method::GET, "/healthz"),
    (Method::GET, "/theme.css"),
    (Method::GET, "/api/theme"),
    (Method::GET, "/theme-assets/{name}/logo"),
    (Method::GET, "/theme-assets/{name}/fonts/{file}"),
    (Method::GET, "/api/themes"),
    (Method::GET, "/api/themes/{name}"),
    (Method::GET, "/module-assets/{id}/{file}"),
    (Method::GET, "/api/me"),
    // The installable app (Plan 17 Task 7, server role, public).
    (Method::GET, "/manifest.webmanifest"),
    (Method::GET, "/sw.js"),
    // Sign-in (server role).
    (Method::POST, "/api/login"),
    (Method::POST, "/api/logout"),
    // Invite and reset links (server role, public).
    (Method::POST, "/api/invite/lookup"),
    (Method::POST, "/api/invite/redeem"),
    // Learner routes.
    (Method::GET, "/api/learner"),
    (Method::POST, "/api/learner"),
    (Method::GET, "/api/modules"),
    (Method::GET, "/api/modules/{id}"),
    (Method::GET, "/api/lessons/{id}/{key}"),
    (Method::GET, "/api/lessons/{id}/{key}/files/{*name}"),
    (Method::PUT, "/api/lessons/{id}/{key}/files/{*name}"),
    (Method::DELETE, "/api/lessons/{id}/{key}/files/{*name}"),
    (Method::POST, "/api/lessons/{id}/{key}/check"),
    (Method::GET, "/api/lessons/{id}/{key}/answers"),
    (Method::PUT, "/api/lessons/{id}/{key}/answers"),
    (Method::POST, "/api/lessons/{id}/{key}/hint"),
    (Method::POST, "/api/lessons/{id}/{key}/story"),
    (Method::GET, "/api/progress"),
    (Method::GET, "/api/certificate/{id}"),
    (Method::GET, "/api/prefs"),
    (Method::PUT, "/api/prefs"),
    (Method::POST, "/api/lessons/{id}/{key}/reset"),
    (Method::POST, "/api/lessons/{id}/{key}/run"),
    (Method::POST, "/api/lessons/{id}/{key}/solution"),
    (Method::POST, "/api/lessons/{id}/{key}/preview-check"),
    // A setup lesson's direct tool run (local role only).
    (Method::POST, "/api/lessons/{id}/{key}/tool"),
    (Method::GET, "/api/pty/{id}/{key}"),
    // The pane's trust preflight: in both roles, like the socket.
    (Method::POST, "/api/pty/{id}/{key}/ready"),
    // Local profiles and sync controls (local role).
    (Method::GET, "/api/profiles"),
    (Method::POST, "/api/profiles/{id}/use"),
    (Method::GET, "/api/sync-client/status"),
    (Method::POST, "/api/sync-client/now"),
    (Method::POST, "/api/sync-client/pair"),
    (Method::POST, "/api/sync-client/unpair"),
    (Method::POST, "/api/sync-client/download/{id}/{version}"),
    (Method::POST, "/api/modules/{id}/{version}/trust"),
    // "Quit app" (local role only): stops the local app.
    (Method::POST, "/api/local/quit"),
    // Device pairing (server role): the account side behind the session,
    // the device side behind `Authorization`.
    (Method::POST, "/api/account/pairing-keys"),
    (Method::GET, "/api/account/devices"),
    (Method::POST, "/api/account/devices/{id}/revoke"),
    // A member's event status, table choice and leaderboard (server role,
    // session).
    (Method::GET, "/api/event/status"),
    (Method::POST, "/api/event/team"),
    (Method::GET, "/api/event/leaderboard"),
    // "Assigned to you" (Plan 2e Task 8, server role, session).
    (Method::GET, "/api/assigned"),
    // The phone's offline bundles (Plan 17 Task 4, server role, session).
    (Method::GET, "/api/offline/courses"),
    (Method::GET, "/api/offline/courses/{id}"),
    (Method::POST, "/api/offline/answers"),
    // "Get the app" (Plan 10 Task 11, server role, session).
    (Method::GET, "/api/downloads"),
    (Method::GET, "/downloads/{name}"),
    (Method::POST, "/api/sync/pair"),
    (Method::POST, "/api/sync/push"),
    (Method::GET, "/api/sync/pull"),
    (Method::POST, "/api/sync/unpair"),
    (Method::GET, "/api/sync/modules"),
    (Method::GET, "/api/sync/modules/{id}/{version}"),
    // Admin.
    (Method::PUT, "/api/themes/{name}"),
    (Method::POST, "/api/themes/active"),
    (Method::POST, "/api/themes/import"),
    (Method::PUT, "/api/themes/{name}/logo"),
    (Method::PUT, "/api/themes/{name}/fonts/{file}"),
    (Method::POST, "/api/themes/{name}/duplicate"),
    (Method::POST, "/api/themes/{name}/preview"),
    (Method::GET, "/api/themes/{name}/export"),
    (Method::PUT, "/api/themes/{name}/access"),
    (Method::PUT, "/api/site"),
    (Method::GET, "/api/load-errors"),
    (Method::GET, "/api/admin/users"),
    (Method::POST, "/api/admin/users"),
    (Method::POST, "/api/admin/users/{id}/invite"),
    (Method::POST, "/api/admin/users/{id}/reset"),
    (Method::PATCH, "/api/admin/users/{id}"),
    (Method::GET, "/api/admin/users/{id}/devices"),
    (
        Method::POST,
        "/api/admin/users/{id}/devices/{device}/revoke",
    ),
    // Help (both roles): the authoring guide and starter module for every
    // signed-in person (Phase 18 Task 2).
    (Method::GET, "/api/help/authoring"),
    (Method::GET, "/api/help/starter.zip"),
    // Course management (server role only, Plan 2e).
    (Method::GET, "/api/manage/courses"),
    (Method::POST, "/api/manage/courses/upload"),
    (Method::GET, "/api/manage/jobs/{job}"),
    (Method::GET, "/api/manage/starter.zip"),
    (Method::GET, "/api/manage/authoring"),
    (Method::GET, "/api/manage/courses/{id}"),
    (Method::POST, "/api/manage/courses/{id}/activate"),
    (Method::DELETE, "/api/manage/courses/{id}"),
    (Method::GET, "/api/manage/courses/offline-saved"),
    (
        Method::POST,
        "/api/manage/courses/offline-saved/{id}/{version}/purge",
    ),
    // GitHub sources (Task 5).
    (Method::GET, "/api/manage/sources"),
    (Method::POST, "/api/manage/sources"),
    (Method::DELETE, "/api/manage/sources/{src}"),
    (Method::PUT, "/api/manage/sources/{src}/secret"),
    (Method::DELETE, "/api/manage/sources/{src}/secret"),
    (Method::POST, "/api/manage/sources/{src}/import"),
    (Method::PUT, "/api/manage/courses/{id}/visibility"),
    // The update check (Task 6).
    (Method::GET, "/api/manage/updates"),
    (Method::POST, "/api/manage/updates/check"),
    (Method::POST, "/api/manage/updates/apply"),
    // Assignment (Task 8).
    (Method::GET, "/api/manage/people"),
    (Method::GET, "/api/manage/assignments"),
    (Method::POST, "/api/manage/assignments"),
    (Method::PATCH, "/api/manage/assignments/{a}"),
    (Method::DELETE, "/api/manage/assignments/{a}"),
    (Method::GET, "/api/manage/assignments/{a}/progress"),
    // Standing groups (Task 8 Step 6).
    (Method::GET, "/api/manage/groups"),
    (Method::POST, "/api/manage/groups"),
    (Method::PATCH, "/api/manage/groups/{g}"),
    (Method::DELETE, "/api/manage/groups/{g}"),
    // Insights (Plan 2g Task 7).
    (Method::GET, "/api/manage/insights/courses"),
    (Method::GET, "/api/manage/insights/courses/{id}"),
    (
        Method::GET,
        "/api/manage/insights/courses/{id}/lessons/{key}",
    ),
    (Method::GET, "/api/manage/insights/people"),
    (Method::POST, "/api/manage/insights/refresh"),
    // Facilitator (server role only).
    (Method::GET, "/api/facilitator/events"),
    (Method::POST, "/api/facilitator/events"),
    (Method::GET, "/api/facilitator/events/{id}"),
    (Method::PATCH, "/api/facilitator/events/{id}"),
    (Method::DELETE, "/api/facilitator/events/{id}"),
    (Method::POST, "/api/facilitator/events/{id}/teams"),
    (Method::PATCH, "/api/facilitator/events/{id}/teams/{team}"),
    (Method::POST, "/api/facilitator/events/{id}/transition"),
    (Method::GET, "/api/facilitator/events/{id}/leaderboard"),
    (Method::GET, "/api/facilitator/events/{id}/board"),
    (Method::POST, "/api/facilitator/events/{id}/awards"),
    (
        Method::POST,
        "/api/facilitator/events/{id}/awards/{award}/void",
    ),
    (Method::GET, "/api/facilitator/modules"),
    (Method::GET, "/api/facilitator/users"),
    (Method::POST, "/api/facilitator/events/{id}/members"),
    (Method::PATCH, "/api/facilitator/events/{id}/members/{user}"),
    (
        Method::DELETE,
        "/api/facilitator/events/{id}/members/{user}",
    ),
];
