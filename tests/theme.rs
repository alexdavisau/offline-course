use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use trainer::module::load_modules;
use trainer::theme::{contrast, contrast_warnings, mix, parse_theme, ThemeStore};
use trainer::web::{app, AppState, SharedModules};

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
    let modules = Arc::new(SharedModules::new(modules, load_errors));
    app(AppState::local(modules, data, 4747, None).unwrap())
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
    // A built-in theme is a skin: the deployment is "Training".
    assert_eq!(v["app_name"], "Training");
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

#[cfg(unix)]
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

/// Every text/background pair web/style.css renders lives in
/// `trainer::theme::rendered_pairs`, which the configurator's warnings use
/// too; the built-ins must pass all of them.
#[test]
fn builtin_themes_pass_contrast_for_rendered_pairs() {
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    for n in ["arcade", "studio", "playground"] {
        let w = contrast_warnings(&store.get(n).unwrap());
        assert!(w.is_empty(), "{n}: {w:#?}");
    }
}

#[test]
fn low_contrast_fail_colour_is_warned_with_both_thresholds() {
    let src = arcade().replace("fail = \"#FF7A59\"", "fail = \"#3A2A30\"");
    let w = contrast_warnings(&parse_theme("mine", &src).unwrap());
    assert!(
        w.iter()
            .any(|m| m.starts_with("fail on surface") && m.ends_with("below 4.5:1")),
        "{w:#?}"
    );
    assert!(
        w.iter()
            .any(|m| m.starts_with("fail on fail tint") && m.ends_with("below 3:1")),
        "{w:#?}"
    );
    // The dark set of a both-mode theme gets the same pairs.
    // Only the [colours_dark] block uses Arcade's fail colour.
    let src = both_theme().replace("fail = \"#FF7A59\"", "fail = \"#3A2A30\"");
    let w = contrast_warnings(&parse_theme("both", &src).unwrap());
    assert!(
        w.iter().any(|m| m.starts_with("dark fail on surface")),
        "{w:#?}"
    );
    assert!(
        !w.iter().any(|m| m.starts_with("fail on")),
        "light set untouched: {w:#?}"
    );
}

#[test]
fn display_name_limit_counts_characters() {
    let name: String = "漢".repeat(25);
    let src = arcade().replace("name = \"Arcade\"", &format!("name = \"{name}\""));
    let dir = tempfile::tempdir().unwrap();
    let store = ThemeStore::new(dir.path());
    let t = store.save("cjk", &src).unwrap();
    assert_eq!(t.display_name, name);
    let d = store.duplicate("cjk", "cjk-2").unwrap();
    assert_eq!(d.display_name, format!("{name} copy"));
    let long: String = "漢".repeat(61);
    let src = arcade().replace("name = \"Arcade\"", &format!("name = \"{long}\""));
    assert!(errors(&src)
        .iter()
        .any(|e| e.contains("name must be 1 to 60 characters")));
}

#[test]
fn style_css_mixes_match_the_rust_constants() {
    let css = std::fs::read_to_string("web/style.css").unwrap();
    let tint = (trainer::theme::STATUS_TINT * 100.0).round();
    for token in ["pass", "fail", "xp", "accent"] {
        let want =
            format!("--{token}-tint: color-mix(in srgb, var(--{token}) {tint}%, var(--surface));");
        assert!(css.contains(&want), "{want}");
    }
    let meta = (trainer::theme::CONTINUE_META_TEXT * 100.0).round();
    let want = format!("color-mix(in srgb, var(--text) {meta}%, var(--muted))");
    assert!(css.contains(&want), "{want}");
}

#[test]
fn mix_matches_color_mix() {
    assert_eq!(mix("#FFFFFF", 0.5, "#000000"), "#808080");
    assert_eq!(mix("#2563EB", 0.14, "#FFFFFF"), "#E0E9FC");
}

#[test]
fn logos_stay_png_or_webp_after_lesson_images_added_jpeg() {
    use trainer::theme::check_logo;
    assert_eq!(check_logo(b"\x89PNG\r\n\x1a\n").unwrap().1, "image/png");
    assert_eq!(check_logo(b"RIFF\0\0\0\0WEBP").unwrap().1, "image/webp");
    assert!(check_logo(b"\xff\xd8\xff\xe0jpeg").is_err());
    assert!(check_logo(b"<svg/>").is_err());
}

/// Run output keeps query results as columns: no wrapping, it scrolls sideways in its own box.
#[test]
fn run_output_scrolls_sideways_instead_of_wrapping() {
    let css = std::fs::read_to_string("web/style.css").unwrap();
    let start = css
        .find(".run-output pre {")
        .expect("a .run-output pre rule");
    let rule = &css[start..start + css[start..].find('}').unwrap()];
    assert!(rule.contains("white-space: pre;"), "{rule}");
    assert!(rule.contains("overflow-x: auto"), "{rule}");
    assert!(
        !rule.contains("pre-wrap") && !rule.contains("break-word"),
        "{rule}"
    );
}

/// Inline code in lesson text and hints wraps, so a long command or path
/// can't push a phone page sideways. Code blocks keep their own sideways
/// scroll.
#[test]
fn lesson_inline_code_wraps() {
    let css = std::fs::read_to_string("web/style.css").unwrap();
    let start = css
        .find(".lesson-body :not(pre) > code,\n.hint-box :not(pre) > code {")
        .expect("one rule for inline code in .lesson-body and .hint-box");
    let rule = &css[start..start + css[start..].find('}').unwrap()];
    assert!(rule.contains("overflow-wrap: anywhere;"), "{rule}");
}

// ---- symlink containment (issue #4) ----------------------------------------

#[cfg(unix)]
/// An outside folder holding a valid theme, a logo and a font, linked in as
/// `{data}/themes/evil`.
fn evil_theme(data: &Path) -> tempfile::TempDir {
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(outside.path().join("fonts")).unwrap();
    std::fs::write(outside.path().join("theme.toml"), arcade()).unwrap();
    std::fs::write(outside.path().join("logo.png"), b"\x89PNG").unwrap();
    std::fs::write(outside.path().join("fonts/a.woff2"), b"wOF2").unwrap();
    std::fs::create_dir_all(data.join("themes")).unwrap();
    std::os::unix::fs::symlink(outside.path(), data.join("themes/evil")).unwrap();
    outside
}

#[cfg(unix)]
async fn send(app: &axum::Router, method: &str, path: &str, body: &str) -> StatusCode {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("host", HOST)
        .header("origin", "http://127.0.0.1:4747")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

#[cfg(unix)]
#[tokio::test]
async fn symlinked_theme_dir_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let _outside = evil_theme(dir.path());
    let store = ThemeStore::new(dir.path());
    let listed = store.list().into_iter().find(|t| t.name == "evil").unwrap();
    assert!(listed.error.is_some(), "listed as broken: {listed:?}");
    assert!(store.get("evil").is_err());
    assert!(store.source("evil").is_err());
    assert!(store.export("evil").is_err());
    assert!(store.asset_path("evil", "logo.png").is_none());
    assert!(store.asset_path("evil", "fonts/a.woff2").is_none());
    assert!(store.set_active("evil").is_err());
    assert!(store.duplicate("evil", "copy").is_err());
    assert!(store.upload_logo("evil", b"\x89PNG\r\n\x1a\n").is_err());
    assert!(!dir.path().join("themes/copy").exists());

    let app = router(dir.path());
    for p in [
        "/theme-assets/evil/logo",
        "/theme-assets/evil/fonts/a.woff2",
    ] {
        assert_eq!(fetch(&app, p).await.0, StatusCode::NOT_FOUND, "{p}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn save_does_not_write_through_symlinked_theme_dir() {
    let dir = tempfile::tempdir().unwrap();
    let outside = evil_theme(dir.path());
    let before = std::fs::read_to_string(outside.path().join("theme.toml")).unwrap();
    let app = router(dir.path());
    let body = serde_json::json!({ "toml": arcade().replace("Arcade", "Pwned") }).to_string();
    let status = send(&app, "PUT", "/api/themes/evil", &body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        std::fs::read_to_string(outside.path().join("theme.toml")).unwrap(),
        before
    );
    let names: Vec<_> = std::fs::read_dir(outside.path())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    assert!(!names.iter().any(|n| n.starts_with(".tmp-")), "{names:?}");
}

#[cfg(unix)]
#[test]
fn symlinked_themes_root_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir(outside.path().join("mine")).unwrap();
    std::fs::write(outside.path().join("mine/theme.toml"), arcade()).unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("themes")).unwrap();
    let store = ThemeStore::new(dir.path());
    assert!(store.get("mine").is_err());
    assert!(store.list().iter().all(|t| t.builtin));
    assert!(store.save("fresh", &arcade()).is_err());
    assert!(store.asset_path("mine", "theme.toml").is_none());
    assert!(!outside.path().join("fresh").exists());
}

#[cfg(unix)]
/// A real theme folder whose `theme.toml` is a link to a file elsewhere:
/// refused everywhere, and the other file's text never shows.
#[tokio::test]
async fn symlinked_theme_toml_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let secret = arcade().replace("Arcade", "OutsideSecret");
    std::fs::write(outside.path().join("other.toml"), &secret).unwrap();
    let t = dir.path().join("themes/mine");
    std::fs::create_dir_all(&t).unwrap();
    std::os::unix::fs::symlink(outside.path().join("other.toml"), t.join("theme.toml")).unwrap();
    let store = ThemeStore::new(dir.path());
    let listed = store.list().into_iter().find(|t| t.name == "mine").unwrap();
    assert!(listed.error.is_some(), "listed as broken: {listed:?}");
    assert!(!format!("{listed:?}").contains("OutsideSecret"));
    assert!(store.get("mine").is_err());
    assert!(store.source("mine").is_err());
    assert!(store.export("mine").is_err());
    assert!(store.set_active("mine").is_err());
    assert!(store.upload_logo("mine", b"\x89PNG\r\n\x1a\n").is_err());

    let app = router(dir.path());
    for p in ["/api/themes/mine", "/api/themes"] {
        let (_, _, body) = fetch(&app, p).await;
        assert!(!body.contains("OutsideSecret"), "{p}: {body}");
    }
    assert_ne!(fetch(&app, "/api/themes/mine").await.0, StatusCode::OK);
}

#[cfg(unix)]
/// A theme whose `fonts/` is a link: a font upload is refused and writes
/// nothing through it, and a theme naming a font there doesn't load.
#[test]
fn symlinked_fonts_dir_upload_refused() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("a.woff2"), b"wOF2").unwrap();
    let t = dir.path().join("themes/mine");
    std::fs::create_dir_all(&t).unwrap();
    std::fs::write(t.join("theme.toml"), arcade()).unwrap();
    std::os::unix::fs::symlink(outside.path(), t.join("fonts")).unwrap();
    let store = ThemeStore::new(dir.path());
    let mut woff2 = b"wOF2".to_vec();
    woff2.resize(64, 0);
    assert!(store.upload_font("mine", "b.woff2", &woff2).is_err());
    assert!(!outside.path().join("b.woff2").exists());
    let with_font = arcade().replace("body = \"IBM Plex Sans\"", "body = \"fonts/a.woff2\"");
    assert_ne!(with_font, arcade());
    let err = store.check("mine", &with_font).unwrap_err();
    assert!(err[0].contains("has not been uploaded"), "{err:?}");
}
