//! The frontend's static files are revalidated on every load, in both
//! roles: `Cache-Control: no-cache` and a strong `ETag` of the bytes, with
//! 304 for a matching `If-None-Match`. Without it a proxy in front of the
//! server (Cloudflare) kept old JavaScript for hours after a deploy.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use trainer::server::{CookieSecure, ServerConfig};
use trainer::web::{app, AppState, SharedModules};

const SERVER_HOST: &str = "192.168.1.22:8747";

fn modules() -> Arc<SharedModules> {
    Arc::new(SharedModules::new(vec![], vec![]))
}

/// The two roles' apps, each with the Host it answers to.
fn apps(data: &tempfile::TempDir) -> Vec<(Router, &'static str)> {
    let local_dir = data.path().join("local");
    let server_dir = data.path().join("server");
    std::fs::create_dir_all(&local_dir).unwrap();
    std::fs::create_dir_all(&server_dir).unwrap();
    let local = AppState::local(modules(), &local_dir, 4747, None).unwrap();
    let config = ServerConfig {
        bind: "0.0.0.0:8747".parse().unwrap(),
        public_origins: vec![format!("http://{SERVER_HOST}").parse().unwrap()],
        trusted_proxies: vec![],
        cookie_secure: CookieSecure::Auto,
        data_dir: server_dir.clone(),
        modules_dir: Some(server_dir),
        facilitator_course_scope: Default::default(),
        update_check_hours: trainer::server::DEFAULT_UPDATE_CHECK_HOURS,
        downloads_dir: None,
    };
    let server = AppState::server(modules(), config).unwrap();
    vec![(app(local), "127.0.0.1:4747"), (app(server), SERVER_HOST)]
}

async fn fetch(
    app: &Router,
    host: &str,
    path: &str,
    if_none_match: Option<&str>,
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut req = Request::get(path).header("host", host);
    if let Some(tag) = if_none_match {
        req = req.header(header::IF_NONE_MATCH, tag);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    (status, headers, body)
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[tokio::test]
async fn static_files_revalidate_with_etag() {
    let data = tempfile::tempdir().unwrap();
    for (app, host) in apps(&data) {
        let mut tags = Vec::new();
        // A script, the shell, a client-side route (the shell again) and a
        // stylesheet.
        for path in ["/views/lesson.js", "/", "/modules/python", "/style.css"] {
            let (status, h, body) = fetch(&app, host, path, None).await;
            assert_eq!(status, StatusCode::OK, "{host} {path}");
            assert_eq!(h[header::CACHE_CONTROL], "no-cache", "{host} {path}");
            let etag = h[header::ETAG].to_str().unwrap().to_string();
            // Strong, and made from the bytes sent.
            assert_eq!(etag, format!("\"{}\"", hex_sha256(&body)), "{host} {path}");

            // The same version again: 304, the same tag, no body.
            for sent in [etag.clone(), format!("W/{etag}"), format!("\"x\", {etag}")] {
                let (status, h, body) = fetch(&app, host, path, Some(&sent)).await;
                assert_eq!(status, StatusCode::NOT_MODIFIED, "{host} {path} {sent}");
                assert_eq!(h[header::ETAG], etag.as_str());
                assert_eq!(h[header::CACHE_CONTROL], "no-cache");
                assert!(body.is_empty(), "{host} {path}");
            }
            // An older version: the whole file.
            let (status, _, body) = fetch(&app, host, path, Some("\"old\"")).await;
            assert_eq!(status, StatusCode::OK, "{host} {path}");
            assert!(!body.is_empty());
            tags.push(etag);
        }
        // `If-None-Match: *` matches any version of an asset.
        let (status, h, body) = fetch(&app, host, "/views/lesson.js", Some("*")).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{host}");
        assert_eq!(h[header::ETAG], tags[0].as_str());
        assert!(body.is_empty());
        // HEAD: the same headers, no body.
        let req = Request::head("/views/lesson.js")
            .header("host", host)
            .body(Body::empty())
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{host}");
        assert_eq!(res.headers()[header::ETAG], tags[0].as_str());
        assert_eq!(res.headers()[header::CACHE_CONTROL], "no-cache");
        assert!(res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/javascript"));
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty(), "{host}: HEAD sent {} bytes", body.len());

        // Different files, different tags; a client-side route is the shell.
        assert_ne!(tags[0], tags[1], "{host}");
        assert_eq!(tags[1], tags[2], "{host}");
        assert_ne!(tags[1], tags[3], "{host}");

        // API answers keep their own headers.
        let (_, h, _) = fetch(&app, host, "/healthz", None).await;
        assert!(h.get(header::ETAG).is_none(), "{host}");
        assert!(h.get(header::CACHE_CONTROL).is_none(), "{host}");
        let (status, h, _) = fetch(&app, host, "/api/nothing-here", Some("*")).await;
        assert_ne!(status, StatusCode::NOT_MODIFIED, "{host}");
        assert!(h.get(header::ETAG).is_none(), "{host}");
    }
}
