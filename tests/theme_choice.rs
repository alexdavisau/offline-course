//! Phase 15: the app name and each person's theme (Theme_Choice_Design).
//! Alex's five acceptance cases first (section 1), then section 6's
//! extra cases: the default can't be restricted or unapproved, new and
//! imported themes start unapproved, an unavailable saved choice falls
//! back to the default and is kept, the visibility rule round trip, a
//! facilitator can't approve, and the upgrade keeps the header's name.
//! The eligibility rule itself is unit tested in `src/theme/access.rs`;
//! a sync push's theme in `tests/sync_server.rs`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use trainer::accounts::{SystemClock, User, UserRole};
use trainer::courses::groups::GroupChange;
use trainer::courses::CourseStore;
use trainer::module::load_modules;
use trainer::server::{ServerConfig, ServerHooks};
use trainer::theme::ThemeStore;
use trainer::web::auth::SESSION_COOKIE;
use trainer::web::{app, AppState, LibrarySource, SharedModules};

const HOST: &str = "192.168.1.22:8747";
const ORIGIN: &str = "http://192.168.1.22:8747";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

struct Env {
    _tmp: tempfile::TempDir,
    data: PathBuf,
    state: AppState,
    courses: Arc<CourseStore>,
    app: Router,
    ada: User,
    fay: User,
    kim: User,
    lee: User,
}

impl Env {
    fn new() -> Self {
        Self::with_data(|_| {})
    }

    /// A server whose data folder `before` prepares first (the upgrade).
    fn with_data(before: impl FnOnce(&Path)) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let data = tmp.path().join("data");
        std::fs::create_dir_all(&data).unwrap();
        before(&data);
        let bundled = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures_events");
        let courses =
            Arc::new(CourseStore::open(&data.join("progress.db"), Arc::new(SystemClock)).unwrap());
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(bundled.clone()),
            data_dir: data.clone(),
            courses: courses.clone(),
        });
        let config = ServerConfig {
            bind: "0.0.0.0:8747".parse().unwrap(),
            public_origins: vec![ORIGIN.parse().unwrap()],
            trusted_proxies: Vec::new(),
            cookie_secure: Default::default(),
            data_dir: data.clone(),
            modules_dir: Some(bundled),
            facilitator_course_scope: Default::default(),
            update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
            downloads_dir: None,
        };
        let state =
            AppState::server_with(Arc::new(modules), config, ServerHooks::default()).unwrap();
        let peer: std::net::SocketAddr = "192.168.1.50:50000".parse().unwrap();
        let app = app(state.clone()).layer(MockConnectInfo(peer));
        let server = state.server.clone().unwrap();
        let user = |name: &str, roles: &[UserRole]| {
            server
                .accounts
                .create_user(name, name, None, roles)
                .unwrap()
        };
        // `brand`: a user theme (a copy of studio, so it starts unapproved).
        if ThemeStore::new(&data).get("brand").is_err() {
            ThemeStore::new(&data).duplicate("studio", "brand").unwrap();
        }
        Env {
            ada: user("ada", &[UserRole::Admin]),
            fay: user("fay", &[UserRole::Learner, UserRole::Facilitator]),
            kim: user("kim", &[UserRole::Learner]),
            lee: user("lee", &[UserRole::Learner]),
            _tmp: tmp,
            data,
            state,
            courses,
            app,
        }
    }

    fn cookie(&self, user: &User) -> String {
        let server = self.state.server.as_deref().unwrap();
        let (secret, _) = server.sessions.create(&user.id).unwrap();
        format!("{SESSION_COOKIE}={secret}")
    }

    async fn raw(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> (StatusCode, Vec<u8>) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", HOST)
            .header("origin", ORIGIN);
        if let Some(u) = user {
            req = req.header("cookie", self.cookie(u));
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes().to_vec();
        (status, bytes)
    }

    async fn json(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let (status, bytes) = self.raw(method, path, user, body).await;
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// `/api/theme` as `user` sees it.
    async fn theme(&self, user: Option<&User>) -> Value {
        let (status, v) = self.json(Method::GET, "/api/theme", user, None).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    /// The names in `/api/theme`'s `eligible` for `user`.
    async fn eligible(&self, user: Option<&User>) -> Vec<String> {
        let v = self.theme(user).await;
        v["eligible"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    }

    async fn css(&self, user: Option<&User>) -> String {
        let (status, bytes) = self.raw(Method::GET, "/theme.css", user, None).await;
        assert_eq!(status, StatusCode::OK);
        String::from_utf8(bytes).unwrap()
    }

    async fn choose(&self, user: &User, theme: Value) -> (StatusCode, Value) {
        self.json(
            Method::PUT,
            "/api/prefs",
            Some(user),
            Some(json!({ "theme": theme })),
        )
        .await
    }

    /// Sets a theme's access as the admin; panics unless it is accepted.
    async fn access(&self, theme: &str, body: Value) -> Value {
        let (status, v) = self.set_access(&self.ada, theme, body).await;
        assert_eq!(status, StatusCode::OK, "{v}");
        v
    }

    async fn set_access(&self, by: &User, theme: &str, body: Value) -> (StatusCode, Value) {
        let path = format!("/api/themes/{theme}/access");
        self.json(Method::PUT, &path, Some(by), Some(body)).await
    }

    /// The admin's theme list entry for `name`.
    async fn listed(&self, name: &str) -> Value {
        let (status, v) = self
            .json(Method::GET, "/api/themes", Some(&self.ada), None)
            .await;
        assert_eq!(status, StatusCode::OK);
        v.as_array()
            .unwrap()
            .iter()
            .find(|t| t["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name} not listed: {v}"))
    }

    /// The names `/api/themes` lists for `user`.
    async fn list_names(&self, user: Option<&User>) -> Vec<String> {
        let (status, v) = self.json(Method::GET, "/api/themes", user, None).await;
        assert_eq!(status, StatusCode::OK);
        v.as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect()
    }

    fn stored_theme(&self, user: &User) -> Option<String> {
        let server = self.state.server.as_deref().unwrap();
        server.prefs.current(&user.id).unwrap().theme
    }

    fn group_of(&self, name: &str, members: &[&User]) -> String {
        let g = self.courses.create_group(name, None).unwrap();
        let change = GroupChange {
            name: None,
            add: members.iter().map(|u| u.id.clone()).collect(),
            remove: Vec::new(),
        };
        self.courses.change_group(&g.id, &change, None).unwrap();
        g.id
    }
}

// ---- Alex's five acceptance cases ------------------------------------------

#[tokio::test]
async fn two_users_choose_independently() {
    let env = Env::new();
    let (status, v) = env.choose(&env.kim, json!("studio")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["theme"], "studio");
    let (status, _) = env.choose(&env.lee, json!("playground")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.theme(Some(&env.kim)).await["name"], "studio");
    assert_eq!(env.theme(Some(&env.lee)).await["name"], "playground");
    // Nobody else's changes: the admin, and the sign-in page, keep the default.
    assert_eq!(env.theme(Some(&env.ada)).await["name"], "arcade");
    assert_eq!(env.theme(None).await["name"], "arcade");
    // The stylesheet each gets follows their own choice.
    assert!(env.css(Some(&env.kim)).await.contains("--accent: #0E6E66"));
    assert!(env.css(Some(&env.lee)).await.contains("--accent: #2563EB"));
    assert!(env.css(None).await.contains("--accent: #F2B544"));
    // kim changing again leaves lee's alone.
    env.choose(&env.kim, Value::Null).await;
    assert_eq!(env.theme(Some(&env.kim)).await["name"], "arcade");
    assert_eq!(env.theme(Some(&env.lee)).await["name"], "playground");
}

#[tokio::test]
async fn a_one_theme_user_has_no_picker() {
    let env = Env::new();
    // Studio for lee only; playground unapproved; brand is new (unapproved).
    env.access(
        "studio",
        json!({"visibility": {"mode": "only", "targets": [{"user": env.lee.id}]}}),
    )
    .await;
    env.access("playground", json!({"approved": false})).await;
    // kim has exactly one theme: the page shows no picker for one.
    let v = env.theme(Some(&env.kim)).await;
    assert_eq!(v["eligible"].as_array().unwrap().len(), 1, "{v}");
    assert_eq!(v["eligible"][0]["name"], "arcade");
    assert_eq!(v["name"], "arcade");
    // lee has two, so gets one.
    assert_eq!(env.eligible(Some(&env.lee)).await, ["arcade", "studio"]);
    // Each picker entry carries a swatch.
    let lee = env.theme(Some(&env.lee)).await;
    assert_eq!(lee["eligible"][1]["swatch"]["accent"], "#0E6E66");
}

#[tokio::test]
async fn an_excluded_user_cant_select_a_theme_by_direct_request() {
    let env = Env::new();
    let g = env.group_of("Night shift", &[&env.lee]);
    env.access(
        "studio",
        json!({"visibility": {"mode": "except", "targets": [{"group": g}]}}),
    )
    .await;
    let (status, v) = env.choose(&env.lee, json!("studio")).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
    assert!(
        v["error"].as_str().unwrap().contains("isn't available"),
        "{v}"
    );
    assert_eq!(env.stored_theme(&env.lee), None);
    assert_eq!(env.theme(Some(&env.lee)).await["name"], "arcade");
    // Absent for them everywhere else too.
    assert!(!env
        .list_names(Some(&env.lee))
        .await
        .contains(&"studio".to_string()));
    let (status, _) = env
        .json(Method::GET, "/api/themes/studio", Some(&env.lee), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // Someone the rule admits may choose it.
    let (status, _) = env.choose(&env.kim, json!("studio")).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn an_unapproved_theme_is_unavailable() {
    let env = Env::new();
    ThemeStore::new(&env.data)
        .upload_logo("brand", PNG)
        .unwrap();
    // brand was duplicated, so it starts unapproved.
    assert_eq!(env.listed("brand").await["access"]["approved"], false);
    for who in [&env.kim, &env.fay] {
        let (status, v) = env.choose(who, json!("brand")).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{v}");
        assert!(!env.eligible(Some(who)).await.contains(&"brand".to_string()));
        assert!(!env
            .list_names(Some(who))
            .await
            .contains(&"brand".to_string()));
    }
    // Its details and files are for admins only.
    for path in ["/api/themes/brand", "/theme-assets/brand/logo"] {
        let (status, _) = env.raw(Method::GET, path, Some(&env.kim), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        let (status, _) = env.raw(Method::GET, path, None, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        let (status, _) = env.raw(Method::GET, path, Some(&env.ada), None).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
    // Approved, it is available, file and all.
    env.access("brand", json!({"approved": true})).await;
    let (status, _) = env.choose(&env.kim, json!("brand")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        env.theme(Some(&env.kim)).await["logo_url"],
        "/theme-assets/brand/logo"
    );
    let (status, _) = env
        .raw(
            Method::GET,
            "/theme-assets/brand/logo",
            Some(&env.kim),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn the_app_name_stays_the_same_whichever_theme() {
    let env = Env::new();
    env.access("brand", json!({"approved": true})).await;
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/site",
            Some(&env.ada),
            Some(json!({"app_name": "  Acme Academy "})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["app_name"], "Acme Academy");
    env.choose(&env.kim, json!("brand")).await;
    env.choose(&env.lee, json!("studio")).await;
    for who in [None, Some(&env.kim), Some(&env.lee), Some(&env.ada)] {
        assert_eq!(env.theme(who).await["app_name"], "Acme Academy");
    }
    // A user theme as the default doesn't rename the app either.
    let (status, _) = env
        .json(
            Method::POST,
            "/api/themes/active",
            Some(&env.ada),
            Some(json!({"name": "brand"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.theme(None).await["name"], "brand");
    assert_eq!(env.theme(None).await["app_name"], "Acme Academy");
    // Plain text, 1 to 40 characters.
    for bad in ["   ", &"x".repeat(41), "two\nlines"] {
        let (status, _) = env
            .json(
                Method::PUT,
                "/api/site",
                Some(&env.ada),
                Some(json!({ "app_name": bad })),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad:?}");
    }
}

// ---- section 6's extra cases -------------------------------------------------

#[tokio::test]
async fn the_default_cant_be_restricted_or_unapproved() {
    let env = Env::new();
    for body in [
        json!({"approved": false}),
        json!({"visibility": {"mode": "only", "targets": [{"user": env.kim.id}]}}),
        json!({"visibility": {"mode": "except", "targets": [{"user": env.kim.id}]}}),
    ] {
        let (status, v) = env.set_access(&env.ada, "arcade", body.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}: {v}");
    }
    let a = env.listed("arcade").await["access"].clone();
    assert_eq!(
        a,
        json!({"approved": true, "visibility": {"mode": "all"}, "default": true})
    );
    // A theme whose row says unapproved, made the default, is approved for
    // everyone while it is.
    env.access("studio", json!({"approved": false})).await;
    env.json(
        Method::POST,
        "/api/themes/active",
        Some(&env.ada),
        Some(json!({"name": "studio"})),
    )
    .await;
    assert_eq!(env.listed("studio").await["access"]["approved"], true);
    assert_eq!(env.theme(Some(&env.kim)).await["name"], "studio");
    // Once it isn't the default, the old one can be restricted.
    let (status, _) = env
        .set_access(&env.ada, "arcade", json!({"approved": false}))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!env
        .eligible(Some(&env.kim))
        .await
        .contains(&"arcade".to_string()));
}

#[tokio::test]
async fn new_duplicated_and_imported_themes_start_unapproved() {
    let env = Env::new();
    let studio = ThemeStore::new(&env.data).source("studio").unwrap();
    // Saved new.
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/themes/fresh",
            Some(&env.ada),
            Some(json!({ "toml": studio })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // Duplicated.
    let (status, _) = env
        .json(
            Method::POST,
            "/api/themes/studio/duplicate",
            Some(&env.ada),
            Some(json!({"new_name": "twin"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    // Imported.
    let (_, export) = env
        .json(
            Method::GET,
            "/api/themes/brand/export",
            Some(&env.ada),
            None,
        )
        .await;
    let mut doc = export.clone();
    doc["name"] = json!("carried");
    let (status, v) = env
        .json(
            Method::POST,
            "/api/themes/import",
            Some(&env.ada),
            Some(doc),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    for name in ["fresh", "twin", "carried", "brand"] {
        assert_eq!(
            env.listed(name).await["access"]["approved"],
            false,
            "{name}"
        );
    }
    // Editing keeps the approval.
    env.access("fresh", json!({"approved": true})).await;
    let (status, _) = env
        .json(
            Method::PUT,
            "/api/themes/fresh",
            Some(&env.ada),
            Some(json!({ "toml": studio })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.listed("fresh").await["access"]["approved"], true);
    // A theme removed by hand and imported again under its name starts
    // unapproved, whatever the old one's row said.
    std::fs::remove_dir_all(env.data.join("themes/fresh")).unwrap();
    let mut doc = export;
    doc["name"] = json!("fresh");
    let (status, _) = env
        .json(
            Method::POST,
            "/api/themes/import",
            Some(&env.ada),
            Some(doc),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(env.listed("fresh").await["access"]["approved"], false);
    // An import refused for a name taken leaves that theme's approval.
    env.access("twin", json!({"approved": true})).await;
    let (_, mut doc) = env
        .json(
            Method::GET,
            "/api/themes/brand/export",
            Some(&env.ada),
            None,
        )
        .await;
    doc["name"] = json!("twin");
    let (status, _) = env
        .json(
            Method::POST,
            "/api/themes/import",
            Some(&env.ada),
            Some(doc),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(env.listed("twin").await["access"]["approved"], true);
}

#[tokio::test]
async fn an_unavailable_saved_choice_resolves_to_the_default_and_is_kept() {
    let env = Env::new();
    env.choose(&env.kim, json!("studio")).await;
    env.access("studio", json!({"approved": false})).await;
    let v = env.theme(Some(&env.kim)).await;
    assert_eq!(v["name"], "arcade");
    assert_eq!(v["chosen"], "studio");
    assert_eq!(v["chosen_unavailable"], true);
    assert_eq!(v["default"], "arcade");
    assert_eq!(env.stored_theme(&env.kim).as_deref(), Some("studio"));
    // The page saves every key at once: the kept choice never blocks it.
    let (status, v) = env
        .json(
            Method::PUT,
            "/api/prefs",
            Some(&env.kim),
            Some(json!({"theme": "studio", "reduced_motion": true})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    // Access back: the choice is back.
    env.access("studio", json!({"approved": true})).await;
    let v = env.theme(Some(&env.kim)).await;
    assert_eq!(
        (v["name"].as_str(), v["chosen_unavailable"].as_bool()),
        (Some("studio"), Some(false))
    );
    // Left a group the rule names: the same.
    let g = env.group_of("Pilots", &[&env.kim]);
    env.access(
        "studio",
        json!({"visibility": {"mode": "only", "targets": [{"group": g}]}}),
    )
    .await;
    assert_eq!(env.theme(Some(&env.kim)).await["name"], "studio");
    let change = GroupChange {
        name: None,
        add: Vec::new(),
        remove: vec![env.kim.id.clone()],
    };
    env.courses.change_group(&g, &change, None).unwrap();
    assert_eq!(env.theme(Some(&env.kim)).await["chosen_unavailable"], true);
    // Picking another clears it.
    env.choose(&env.kim, json!("playground")).await;
    assert_eq!(env.stored_theme(&env.kim).as_deref(), Some("playground"));
    assert_eq!(env.theme(Some(&env.kim)).await["chosen_unavailable"], false);
}

#[tokio::test]
async fn the_visibility_rule_round_trips() {
    let env = Env::new();
    let g = env.group_of("Team A", &[&env.lee]);
    let rule = json!({"mode": "only", "targets": [{"user": env.kim.id}, {"group": g}]});
    let v = env
        .access("brand", json!({"approved": true, "visibility": rule}))
        .await;
    assert_eq!(v["visibility"], rule);
    assert_eq!(v["approved"], true);
    assert_eq!(env.listed("brand").await["access"]["visibility"], rule);
    let (_, detail) = env
        .json(Method::GET, "/api/themes/brand", Some(&env.ada), None)
        .await;
    assert_eq!(detail["access"]["visibility"], rule);
    // It admits exactly whom it names.
    assert!(env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
    assert!(env
        .eligible(Some(&env.lee))
        .await
        .contains(&"brand".to_string()));
    let sam = env
        .state
        .server
        .as_ref()
        .unwrap()
        .accounts
        .create_user("sam", "sam", None, &[UserRole::Learner])
        .unwrap();
    assert!(!env
        .eligible(Some(&sam))
        .await
        .contains(&"brand".to_string()));
    // Approval alone leaves the rule.
    env.access("brand", json!({"approved": false})).await;
    env.access("brand", json!({"approved": true})).await;
    assert_eq!(env.listed("brand").await["access"]["visibility"], rule);
    // Unknown people and groups are refused, unknown themes too.
    for bad in [
        json!({"visibility": {"mode": "only", "targets": [{"user": "nobody"}]}}),
        json!({"visibility": {"mode": "only", "targets": [{"group": "nogroup"}]}}),
        json!({"visibility": {"mode": "hidden"}}),
        json!({"colour": "red"}),
    ] {
        let (status, _) = env.set_access(&env.ada, "brand", bad.clone()).await;
        assert!(status.is_client_error(), "{bad}: {status}");
    }
    let (status, _) = env
        .set_access(&env.ada, "nope", json!({"approved": true}))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    // A group a theme's rule names can't be removed (it would widen an
    // "except" rule).
    let (status, v) = env
        .json(
            Method::DELETE,
            &format!("/api/manage/groups/{g}"),
            Some(&env.ada),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v["error"].as_str().unwrap().contains("brand"), "{v}");
}

#[tokio::test]
async fn a_facilitator_cant_approve_but_sees_every_approved_theme() {
    let env = Env::new();
    for who in [&env.fay, &env.kim] {
        let (status, _) = env
            .set_access(who, "brand", json!({"approved": true}))
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = env
            .json(
                Method::PUT,
                "/api/site",
                Some(who),
                Some(json!({"app_name": "Mine"})),
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }
    let (status, _) = env.set_access(&env.fay, "brand", json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(env.listed("brand").await["access"]["approved"], false);
    // A rule that leaves the facilitator out doesn't hide it from them.
    env.access("brand", json!({"approved": true, "visibility": {"mode": "only", "targets": [{"user": env.kim.id}]}}))
        .await;
    assert!(env
        .eligible(Some(&env.fay))
        .await
        .contains(&"brand".to_string()));
    assert!(!env
        .eligible(Some(&env.lee))
        .await
        .contains(&"brand".to_string()));
    // Anyone not signed in gets the default alone.
    assert_eq!(env.eligible(None).await, ["arcade"]);
}

#[tokio::test]
async fn the_upgrade_keeps_the_headers_name() {
    // Before 0.14.0 the header showed the active user theme's name.
    let env = Env::with_data(|data| {
        let store = ThemeStore::new(data);
        store.duplicate("studio", "brand").unwrap();
        store.set_active("brand").unwrap();
    });
    assert_eq!(env.theme(None).await["app_name"], "Studio copy");
    assert_eq!(env.theme(None).await["name"], "brand");
    // Changing the default theme no longer renames the app.
    env.json(
        Method::POST,
        "/api/themes/active",
        Some(&env.ada),
        Some(json!({"name": "arcade"})),
    )
    .await;
    assert_eq!(env.theme(None).await["app_name"], "Studio copy");
    assert_eq!(env.theme(None).await["name"], "arcade");
    // The old default was approved for everyone at the upgrade (everyone
    // saw it), so switching the default takes it away from nobody.
    assert!(env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
    let a = env.listed("brand").await["access"].clone();
    assert_eq!(
        a,
        json!({"approved": true, "visibility": {"mode": "all"}, "default": false})
    );
    // An admin's later change sticks across restarts: the seed is once only.
    env.access("brand", json!({"approved": false})).await;
    let data = env.data.clone();
    let reopened =
        trainer::theme::access::ThemeAccessStore::open(&data.join("progress.db"), 0, || {
            panic!("seeded twice")
        })
        .unwrap();
    assert!(!reopened.rows().unwrap()["brand"].approved);
    // Under a built-in, it was "Training".
    let plain = Env::new();
    assert_eq!(plain.theme(None).await["app_name"], "Training");
}

#[tokio::test]
async fn the_game_layer_follows_the_chosen_theme() {
    let env = Env::new();
    let src = ThemeStore::new(&env.data).source("brand").unwrap();
    ThemeStore::new(&env.data)
        .save("brand", &src.replace("game = true", "game = false"))
        .unwrap();
    env.access("brand", json!({"approved": true})).await;
    env.choose(&env.kim, json!("brand")).await;
    assert_eq!(env.theme(Some(&env.kim)).await["game"], false);
    assert_eq!(env.theme(Some(&env.lee)).await["game"], true);
    // The locked avatars aren't sent under a theme without the game layer.
    let locked = |v: &Value| {
        v["avatars"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["unlocked"] == false)
    };
    let (_, kim) = env
        .json(Method::GET, "/api/progress", Some(&env.kim), None)
        .await;
    let (_, lee) = env
        .json(Method::GET, "/api/progress", Some(&env.lee), None)
        .await;
    assert!(!locked(&kim), "{kim}");
    assert!(locked(&lee), "{lee}");
}

#[tokio::test]
async fn the_local_app_is_unchanged() {
    let data = tempfile::tempdir().unwrap();
    let (modules, errors) = load_modules(Path::new("tests/fixtures"));
    let state = AppState::local(
        Arc::new(SharedModules::new(modules, errors)),
        data.path(),
        4747,
        None,
    )
    .unwrap();
    let app = app(state);
    let get = |path: &str| {
        Request::builder()
            .uri(path)
            .header("host", "127.0.0.1:4747")
            .body(Body::empty())
            .unwrap()
    };
    let res = app.clone().oneshot(get("/api/theme")).await.unwrap();
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v["name"], "arcade");
    assert_eq!(v["app_name"], "Training");
    assert_eq!(v["eligible"].as_array().unwrap().len(), 1, "{v}");
    // Every theme is listed, as before, without approval details.
    let res = app.clone().oneshot(get("/api/themes")).await.unwrap();
    let v: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v.as_array().unwrap().len(), 3, "{v}");
    assert!(v[0].get("access").is_none());
    // The server settings aren't the local app's.
    let req = Request::builder()
        .method(Method::PUT)
        .uri("/api/site")
        .header("host", "127.0.0.1:4747")
        .header("origin", "http://127.0.0.1:4747")
        .header("content-type", "application/json")
        .body(Body::from(json!({"app_name": "Mine"}).to_string()))
        .unwrap();
    assert_eq!(
        app.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn an_unreadable_rule_stays_closed_when_only_the_approval_changes() {
    let env = Env::new();
    env.access("brand", json!({"approved": true})).await;
    // A rule a later version wrote, which this one can't read.
    let conn = trainer::db::open(&env.data.join("progress.db")).unwrap();
    conn.execute(
        "UPDATE theme_access SET visibility_json = '{\"mode\":\"later\"}' WHERE name = 'brand'",
        [],
    )
    .unwrap();
    assert_eq!(
        env.listed("brand").await["access"]["visibility"],
        Value::Null
    );
    assert!(!env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
    // Saving the approval alone (what the page sends) keeps it closed.
    let v = env.access("brand", json!({"approved": true})).await;
    assert_eq!(v["visibility"], Value::Null);
    assert!(!env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
    // Facilitators (managers) still see an approved theme.
    assert!(env
        .eligible(Some(&env.fay))
        .await
        .contains(&"brand".to_string()));
}

// ---- Phase 18: an empty "who can use it" list means everyone ---------------

/// The raw `visibility_json` stored for theme `name`.
fn stored_rule(env: &Env, name: &str) -> String {
    let conn = trainer::db::open(&env.data.join("progress.db")).unwrap();
    conn.query_row(
        "SELECT visibility_json FROM theme_access WHERE name = ?1",
        [name],
        |r| r.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn theme_only_empty_saves_as_all() {
    let env = Env::new();
    let v = env
        .access(
            "brand",
            json!({"approved": true, "visibility": {"mode": "only", "targets": []}}),
        )
        .await;
    assert_eq!(v["visibility"]["mode"], "all", "{v}");
    assert_eq!(stored_rule(&env, "brand"), r#"{"mode":"all"}"#);
    let (_, detail) = env
        .json(Method::GET, "/api/themes/brand", Some(&env.ada), None)
        .await;
    assert_eq!(detail["access"]["visibility"]["mode"], "all", "{detail}");
    assert!(env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
}

/// For a theme `Only([])` means everyone, so sent for the default it is
/// saved as `All` (200), not refused as a restriction; a real list or an
/// Except rule still is (409).
#[tokio::test]
async fn default_theme_only_empty_is_everyone() {
    let env = Env::new();
    let (status, v) = env
        .set_access(
            &env.ada,
            "arcade",
            json!({"visibility": {"mode": "only", "targets": []}}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["visibility"]["mode"], "all", "{v}");
    assert_eq!(stored_rule(&env, "arcade"), r#"{"mode":"all"}"#);
    for body in [
        json!({"visibility": {"mode": "only", "targets": [{"user": env.kim.id}]}}),
        json!({"visibility": {"mode": "except", "targets": [{"user": env.kim.id}]}}),
    ] {
        let (status, v) = env.set_access(&env.ada, "arcade", body.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}: {v}");
    }
    assert_eq!(
        env.listed("arcade").await["access"],
        json!({"approved": true, "visibility": {"mode": "all"}, "default": true})
    );
}

#[tokio::test]
async fn stored_only_empty_reads_as_everyone() {
    let env = Env::new();
    let conn = trainer::db::open(&env.data.join("progress.db")).unwrap();
    conn.execute(
        "INSERT INTO theme_access (name, approved, visibility_json, updated_by, updated_at) \
         VALUES ('brand', 1, '{\"mode\":\"only\",\"targets\":[]}', NULL, 1) \
         ON CONFLICT (name) DO UPDATE SET approved = 1, \
         visibility_json = excluded.visibility_json",
        [],
    )
    .unwrap();
    assert_eq!(
        env.listed("brand").await["access"]["visibility"]["mode"],
        "all"
    );
    assert!(env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
}

#[tokio::test]
async fn theme_except_rule_kept_until_replaced() {
    let env = Env::new();
    let rule = json!({"mode": "except", "targets": [{"user": env.kim.id}]});
    env.access("brand", json!({"approved": true, "visibility": rule}))
        .await;
    env.access("brand", json!({"approved": false})).await;
    assert_eq!(env.listed("brand").await["access"]["visibility"], rule);
}

#[tokio::test]
async fn unapproving_keeps_the_list() {
    let env = Env::new();
    let rule = json!({"mode": "only", "targets": [{"user": env.lee.id}]});
    env.access("brand", json!({"approved": true, "visibility": rule}))
        .await;
    env.access("brand", json!({"approved": false})).await;
    env.access("brand", json!({"approved": true})).await;
    assert_eq!(env.listed("brand").await["access"]["visibility"], rule);
    assert!(env
        .eligible(Some(&env.lee))
        .await
        .contains(&"brand".to_string()));
    assert!(!env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
}

#[tokio::test]
async fn unreadable_theme_rule_stays_fail_closed() {
    let env = Env::new();
    env.access("brand", json!({"approved": true})).await;
    let conn = trainer::db::open(&env.data.join("progress.db")).unwrap();
    conn.execute(
        "UPDATE theme_access SET visibility_json = '{\"mode\":\"later\"}' WHERE name = 'brand'",
        [],
    )
    .unwrap();
    assert_eq!(
        env.listed("brand").await["access"]["visibility"],
        Value::Null
    );
    assert!(!env
        .eligible(Some(&env.kim))
        .await
        .contains(&"brand".to_string()));
}

#[test]
fn course_only_empty_still_hides() {
    use std::collections::HashSet;
    use trainer::courses::targets::Person;
    use trainer::courses::visibility::{Mode, Visibility};
    let none = HashSet::new();
    let kim = Person {
        id: "kim",
        groups: &none,
    };
    let rule = Visibility {
        mode: Mode::Only(vec![]),
    };
    assert!(!rule.admits(Some(&kim)));
}
