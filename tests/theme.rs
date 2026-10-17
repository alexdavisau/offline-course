use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::progress::ProgressStore;
use trainer::theme::{contrast, contrast_warnings, parse_theme, ThemeStore};
use trainer::web::{app, AppState, SharedModules};
use trainer::workspace::Workspace;

const HOST: &str = "127.0.0.1:4747";

fn arcade() -> String {
    std::fs::read_to_string("themes/arcade/theme.toml").unwrap()
}

fn errors(src: &str) -> Vec<String> {
    parse_theme("t", src)
        .unwrap_err()
        .iter()
        .map(|d| d.to_string())
        .collect()
}

#[test]
fn builtin_themes_parse_and_pass_contrast() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    let list = store.list();
    let names: Vec<_> = list.iter().map(|s| s.name.as_str()).collect();
    for n in ["arcade", "studio", "playground"] {
        assert!(names.contains(&n), "missing built-in {n}");
        let t = store.get(n).unwrap();
        assert_eq!(contrast_warnings(&t), Vec::<String>::new(), "{n}");
    }
}

#[test]
fn contrast_matches_wcag() {
    assert!((contrast("#FFFFFF", "#000000") - 21.0).abs() < 0.01);
    assert!((contrast("#777777", "#FFFFFF") - 4.48).abs() < 0.05);
}

#[test]
fn bad_hex_is_reported_with_line() {
    let src = arcade().replace("#F2B544", "#F2B54");
    let line = src.lines().position(|l| l.starts_with("accent")).unwrap() + 1;
    let errs = errors(&src);
    assert!(
        errs.iter()
            .any(|e| e.contains(&format!("theme.toml:{line}:"))
                && e.contains("must be a #rrggbb colour")),
        "{errs:?}"
    );
}

#[test]
fn missing_token_is_reported() {
    let src = arcade().replace("fail = \"#FF7A59\"\n", "");
    let errs = errors(&src);
    assert!(errs.iter().any(|e| e.contains("fail")), "{errs:?}");
}

#[test]
fn unknown_key_is_reported() {
    let src = arcade().replace("[fonts]", "sparkle = true\n\n[fonts]");
    let errs = errors(&src);
    assert!(errs.iter().any(|e| e.contains("sparkle")), "{errs:?}");
}

#[test]
fn font_path_traversal_rejected() {
    let src = arcade().replace("display = \"Sora\"", "display = \"fonts/../../x.woff2\"");
    let errs = errors(&src);
    assert!(errs.iter().any(|e| e.contains("display")), "{errs:?}");
}

#[test]
fn oversized_theme_rejected() {
    let src = format!("{}\n# {}\n", arcade(), "x".repeat(70_000));
    let errs = errors(&src);
    assert!(errs.iter().any(|e| e.contains("64 KB")), "{errs:?}");
}

#[test]
fn active_falls_back_to_arcade_when_config_names_a_broken_theme() {
    let dir = tempfile::tempdir().unwrap();
    let broken = dir.path().join("themes/broken");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join("theme.toml"), "name = \"Broken\"\n").unwrap();
    std::fs::write(dir.path().join("config.toml"), "theme = \"broken\"\n").unwrap();
    let store = ThemeStore::new(dir.path());
    assert_eq!(store.active().name, "arcade");
    assert!(store.get("broken").is_err());
}

#[test]
fn set_active_persists_and_rejects_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    store.set_active("studio").unwrap();
    assert_eq!(ThemeStore::new(dir.path()).active().name, "studio");
    assert!(store.set_active("nope").is_err());
    assert!(store.set_active("../x").is_err());
}

#[test]
fn user_theme_may_not_reuse_a_builtin_name() {
    let dir = tempfile::tempdir().unwrap();
    let d = dir.path().join("themes/arcade");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("theme.toml"), "name = \"Evil\"\n").unwrap();
    let store = ThemeStore::new(dir.path());
    assert_eq!(store.get("arcade").unwrap().display_name, "Arcade");
}

fn router(data: &Path) -> axum::Router {
    let (modules, load_errors) = load_modules(Path::new("tests/fixtures"));
    app(AppState {
        modules: Arc::new(SharedModules::new(modules, load_errors)),
        store: Arc::new(ProgressStore::open(&data.join("progress.db")).unwrap()),
        workspace: Arc::new(Workspace::new(data)),
        device_id: "dev-test".into(),
        port: 4747,
        data_dir: data.to_path_buf(),
    })
}

async fn fetch(app: &axum::Router, path: &str) -> (StatusCode, String, String) {
    let req = Request::get(path)
        .header("host", HOST)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let ct = res
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, ct, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn theme_css_route_serves_active_theme() {
    let dir = tempfile::tempdir().unwrap();
    let app = router(dir.path());
    let req = Request::get("/theme.css")
        .header("host", HOST)
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let h = res.headers();
    assert!(h["content-type"].to_str().unwrap().starts_with("text/css"));
    assert_eq!(h["cache-control"], "no-store");
    let body =
        String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    assert!(body.contains("--accent: #F2B544"), "{body}");
    assert!(body.contains("/vendor/fonts/sora-latin-600-normal.woff2"));
}

#[tokio::test]
async fn theme_api_describes_active_theme() {
    let dir = tempfile::tempdir().unwrap();
    let app = router(dir.path());
    let (s, _, body) = fetch(&app, "/api/theme").await;
    assert_eq!(s, StatusCode::OK);
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["name"], "arcade");
    assert_eq!(v["display_name"], "Arcade");
    assert_eq!(v["game"], true);
    assert!(v["logo_url"].is_null());
    assert_eq!(v["mode"], "dark");
}

#[tokio::test]
async fn theme_assets_only_serve_allow_listed_files() {
    let dir = tempfile::tempdir().unwrap();
    let t = dir.path().join("themes/mine");
    std::fs::create_dir_all(t.join("fonts")).unwrap();
    std::fs::write(t.join("theme.toml"), "name = \"Mine\"\n").unwrap();
    std::fs::write(t.join("logo.png"), b"\x89PNG").unwrap();
    std::fs::write(t.join("fonts/a.woff2"), b"wOF2").unwrap();
    std::fs::write(dir.path().join("config.toml"), "secret = 1\n").unwrap();
    let app = router(dir.path());

    let (s, ct, _) = fetch(&app, "/theme-assets/mine/logo").await;
    assert_eq!((s, ct.as_str()), (StatusCode::OK, "image/png"));
    let (s, ct, _) = fetch(&app, "/theme-assets/mine/fonts/a.woff2").await;
    assert_eq!((s, ct.as_str()), (StatusCode::OK, "font/woff2"));

    for bad in [
        "/theme-assets/mine/theme.toml",
        "/theme-assets/mine/fonts/theme.toml",
        "/theme-assets/mine/fonts/missing.woff2",
        "/theme-assets/mine/%2E%2E/config.toml",
        "/theme-assets/../config.toml",
        "/theme-assets/mine/fonts/..%2Fa.woff2",
        "/theme-assets/arcade/logo",
    ] {
        let (s, _, body) = fetch(&app, bad).await;
        assert!(
            s == StatusCode::NOT_FOUND || s == StatusCode::BAD_REQUEST,
            "{bad} gave {s}"
        );
        assert!(!body.contains("secret"), "{bad}");
    }
}

#[test]
fn both_mode_puts_dark_set_in_media_query() {
    let dark = arcade().replace("mode = \"dark\"", "mode = \"both\"");
    let light = std::fs::read_to_string("themes/studio/theme.toml")
        .unwrap()
        .replace("mode = \"light\"", "mode = \"both\"");
    let colours_of = |s: &str| {
        s.split("[code]")
            .next()
            .unwrap()
            .split("[colours]")
            .nth(1)
            .unwrap()
            .to_string()
    };
    let src = format!("{}\n[colours_dark]{}", light, colours_of(&dark));
    let t = parse_theme("both", &src).unwrap();
    let css = trainer::theme::render_css(&t);
    let (root, media) = css
        .split_once("@media (prefers-color-scheme: dark)")
        .unwrap();
    assert!(root.contains("--accent: #0E6E66"));
    assert!(media.contains("--accent: #F2B544"));
    assert!(errors(&src.replace("[colours_dark]", "[colours_x]")).len() == 1);
}

#[test]
fn every_builtin_font_file_is_vendored() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    for s in store.list() {
        let css = trainer::theme::render_css(&store.get(&s.name).unwrap());
        for url in css.split("url(").skip(1) {
            let path = url.split(')').next().unwrap();
            assert!(
                Path::new("web")
                    .join(path.trim_start_matches('/'))
                    .is_file(),
                "{path}"
            );
        }
    }
}

fn both_theme() -> String {
    let dark = arcade().replace("mode = \"dark\"", "mode = \"both\"");
    let light = std::fs::read_to_string("themes/studio/theme.toml")
        .unwrap()
        .replace("mode = \"light\"", "mode = \"both\"");
    let colours = dark
        .split("[code]")
        .next()
        .unwrap()
        .split("[colours]")
        .nth(1)
        .unwrap()
        .to_string();
    format!("{light}\n[colours_dark]{colours}\n[code_dark]\nkeyword = \"#9C8CFF\"\n")
}

#[test]
fn both_mode_contrast_checked_in_both_schemes() {
    let ok = parse_theme("both", &both_theme()).unwrap();
    assert_eq!(contrast_warnings(&ok), Vec::<String>::new());
    // Light base uses light defaults, dark block uses [code_dark].
    let css = trainer::theme::render_css(&ok);
    let (root, media) = css
        .split_once("@media (prefers-color-scheme: dark)")
        .unwrap();
    assert!(root.contains("--code-keyword: #6D28D9"));
    assert!(media.contains("--code-keyword: #9C8CFF"));

    let bad_light = both_theme().replace("string = \"#15803D\"", "string = \"#CCCCCC\"");
    let w = contrast_warnings(&parse_theme("both", &bad_light).unwrap());
    assert!(w.iter().any(|m| m.starts_with("code string")), "{w:?}");

    let bad_dark = both_theme().replace("keyword = \"#9C8CFF\"\n", "keyword = \"#222222\"\n");
    let w = contrast_warnings(&parse_theme("both", &bad_dark).unwrap());
    assert!(
        w.iter().any(|m| m.starts_with("dark code keyword")),
        "{w:?}"
    );
}

#[test]
fn symlinked_fonts_dir_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("a.woff2"), b"wOF2").unwrap();
    let t = dir.path().join("themes/mine");
    std::fs::create_dir_all(&t).unwrap();
    std::fs::write(t.join("theme.toml"), "name = \"Mine\"\n").unwrap();
    std::os::unix::fs::symlink(outside.path(), t.join("fonts")).unwrap();
    let store = ThemeStore::new(dir.path());
    assert!(store.asset_path("mine", "fonts/a.woff2").is_none());
}

/// `color-mix(in srgb, a p%, b)`: each sRGB channel mixed linearly, as the
/// browser does for the shades style.css derives from the tokens.
fn mix(a: &str, p: f64, b: &str) -> String {
    let ch = |h: &str, i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap() as f64;
    let c = |i| (ch(a, i) * p + ch(b, i) * (1.0 - p)).round() as u8;
    format!("#{:02X}{:02X}{:02X}", c(1), c(3), c(5))
}

/// Every text/background pair web/style.css renders, measured for each
/// built-in theme. Keep this list in step with style.css.
#[test]
fn builtin_themes_pass_contrast_for_rendered_pairs() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    let mut bad = Vec::new();
    for n in ["arcade", "studio", "playground"] {
        let t = store.get(n).unwrap();
        let c = &t.colours;
        let k = &t.code;
        // The 14% status tints behind tags, outcomes and the continue banner.
        let tint = |x: &str| mix(x, 0.14, &c.surface);
        let banner = tint(&c.xp);
        let banner_meta = mix(&c.text, 0.75, &c.muted);
        let text_pairs: Vec<(&str, String, String)> = vec![
            ("text on ground", c.text.clone(), c.ground.clone()),
            ("text on surface", c.text.clone(), c.surface.clone()),
            ("text on raised", c.text.clone(), c.raised.clone()),
            ("text on pass tint", c.text.clone(), tint(&c.pass)),
            ("text on fail tint", c.text.clone(), tint(&c.fail)),
            ("text on xp tint", c.text.clone(), tint(&c.xp)),
            ("text on accent tint", c.text.clone(), tint(&c.accent)),
            ("continue meta on banner", banner_meta, banner.clone()),
            ("muted on ground", c.muted.clone(), c.ground.clone()),
            ("muted on surface", c.muted.clone(), c.surface.clone()),
            ("muted on raised", c.muted.clone(), c.raised.clone()),
            ("accent link on ground", c.accent.clone(), c.ground.clone()),
            (
                "accent link on surface",
                c.accent.clone(),
                c.surface.clone(),
            ),
            ("accent badge on raised", c.accent.clone(), c.raised.clone()),
            ("fail error on ground", c.fail.clone(), c.ground.clone()),
            ("fail error on surface", c.fail.clone(), c.surface.clone()),
            ("on-accent on accent", c.on_accent.clone(), c.accent.clone()),
            ("ground on xp (level badge)", c.ground.clone(), c.xp.clone()),
            ("ground on def tile", c.ground.clone(), k.def.clone()),
            ("ground on string tile", c.ground.clone(), k.string.clone()),
            ("ground on accent tile", c.ground.clone(), c.accent.clone()),
            ("ground on xp tile", c.ground.clone(), c.xp.clone()),
            ("ground on number tile", c.ground.clone(), k.number.clone()),
            (
                "you'll use label (xp) on surface",
                c.xp.clone(),
                c.surface.clone(),
            ),
            (
                "ground on xp (pass moment XP)",
                c.ground.clone(),
                c.xp.clone(),
            ),
            // My progress: mastery counts take their status colour; recent
            // XP is accent; a finished chapter card sits on the pass tint.
            (
                "mastered count (pass) on surface",
                c.pass.clone(),
                c.surface.clone(),
            ),
            (
                "learning count (accent) on surface",
                c.accent.clone(),
                c.surface.clone(),
            ),
            (
                "again count (fail) on surface",
                c.fail.clone(),
                c.surface.clone(),
            ),
            (
                "chapter project (muted) on pass tint",
                c.muted.clone(),
                tint(&c.pass),
            ),
        ];
        for (what, fg, bg) in text_pairs {
            let r = contrast(&fg, &bg);
            if r < 4.5 {
                bad.push(format!("{n}: {what} ({fg} on {bg}) is {r:.2}:1"));
            }
        }
        // Icons and ticks are non-text graphics: 3:1 (WCAG 1.4.11).
        for (what, fg, bg) in [
            ("pass tick on pass tint", &c.pass, tint(&c.pass)),
            ("fail tick on fail tint", &c.fail, tint(&c.fail)),
            ("flame on raised", &c.fail, c.raised.clone()),
            ("pass tick on surface", &c.pass, c.surface.clone()),
            ("goal mark on pass disc", &c.ground, c.pass.clone()),
            ("goal mark on fail disc", &c.ground, c.fail.clone()),
            ("fail disc on surface", &c.fail, c.surface.clone()),
            ("pass tick on pass-moment tint", &c.pass, tint(&c.pass)),
            ("strip star (accent) on ground", &c.accent, c.ground.clone()),
            ("done strip segment on ground", &c.pass, c.ground.clone()),
            ("level ring (xp) on surface", &c.xp, c.surface.clone()),
            (
                "streak day dot (fail) on surface",
                &c.fail,
                c.surface.clone(),
            ),
        ] {
            let r = contrast(fg, &bg);
            if r < 3.0 {
                bad.push(format!("{n}: {what} ({fg} on {bg}) is {r:.2}:1"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn mix_matches_color_mix() {
    assert_eq!(mix("#FFFFFF", 0.5, "#000000"), "#808080");
    assert_eq!(mix("#2563EB", 0.14, "#FFFFFF"), "#E0E9FC");
}
