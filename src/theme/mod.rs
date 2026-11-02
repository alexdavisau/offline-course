//! Themes: parsing, validation, CSS rendering and contrast. The on-disk
//! store (built-ins, user themes, uploads, export and import) is in
//! [`store`].

use std::fmt::Write as _;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::diag::Diagnostic;

pub mod access;
pub mod base64;
mod store;

pub use store::{
    check_font, check_logo, ExportFont, ExportLogo, StoreError, ThemeExport, ThemeStore,
    MAX_FONT_BYTES, MAX_LOGO_BYTES,
};

const MAX_THEME_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Dark,
    Light,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Colours {
    pub ground: String,
    pub surface: String,
    pub raised: String,
    pub line: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub on_accent: String,
    pub xp: String,
    pub pass: String,
    pub fail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CodeColours {
    pub keyword: String,
    pub string: String,
    pub number: String,
    pub comment: String,
    pub def: String,
    pub builtin: String,
    pub operator: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FontRef {
    System,
    /// A family vendored under `/vendor/fonts/`.
    Builtin(String),
    /// `fonts/<file>.woff2` inside the theme folder.
    File(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fonts {
    pub display: FontRef,
    pub body: FontRef,
    pub mono: FontRef,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Theme {
    /// The folder name: `[a-z0-9-]{1,40}`.
    pub name: String,
    pub display_name: String,
    pub mode: Mode,
    pub colours: Colours,
    pub colours_dark: Option<Colours>,
    pub code: CodeColours,
    /// Dark-scheme code colours; present only for `mode = "both"`.
    pub code_dark: Option<CodeColours>,
    pub fonts: Fonts,
    pub radius: u8,
    pub game: bool,
    /// File name of the logo inside the theme folder, if one exists.
    pub logo: Option<String>,
}

/// Serialised as it is written in theme.toml: `system`, a family name or
/// `fonts/<file>.woff2`.
impl Serialize for FontRef {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            FontRef::System => s.serialize_str("system"),
            FontRef::Builtin(n) | FontRef::File(n) => s.serialize_str(n),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeSummary {
    pub name: String,
    pub display_name: String,
    pub builtin: bool,
    /// Why the theme cannot be used, if it cannot.
    pub error: Option<String>,
}

// ---- raw TOML shape -------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTheme {
    name: String,
    mode: Mode,
    radius: Option<u8>,
    game: Option<bool>,
    colours: Option<RawColours>,
    colours_dark: Option<RawColours>,
    code: Option<RawCode>,
    code_dark: Option<RawCode>,
    fonts: Option<RawFonts>,
}

macro_rules! raw_struct {
    ($raw:ident { $($f:ident),* }) => {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct $raw { $($f: Option<String>),* }
    };
}
raw_struct!(RawColours {
    ground,
    surface,
    raised,
    line,
    text,
    muted,
    accent,
    on_accent,
    xp,
    pass,
    fail
});
raw_struct!(RawCode {
    keyword,
    string,
    number,
    comment,
    def,
    builtin,
    operator
});
raw_struct!(RawFonts {
    display,
    body,
    mono
});

// ---- built-in font table --------------------------------------------------

#[derive(Clone, Copy)]
enum Kind {
    Sans,
    Serif,
    Mono,
}

/// Vendored families: (name, slug, weights, generic fallback).
const FAMILIES: &[(&str, &str, &[u16], Kind)] = &[
    ("Sora", "sora", &[600, 700], Kind::Sans),
    (
        "IBM Plex Sans",
        "ibm-plex-sans",
        &[400, 500, 600],
        Kind::Sans,
    ),
    ("JetBrains Mono", "jetbrains-mono", &[400, 600], Kind::Mono),
    ("Newsreader", "newsreader", &[600], Kind::Serif),
    ("Public Sans", "public-sans", &[400, 600], Kind::Sans),
    ("Fredoka", "fredoka", &[600], Kind::Sans),
    ("Nunito Sans", "nunito-sans", &[400, 700], Kind::Sans),
];

/// The vendored font families a theme may name.
pub fn builtin_families() -> Vec<&'static str> {
    FAMILIES.iter().map(|f| f.0).collect()
}

fn family(name: &str) -> Option<&'static (&'static str, &'static str, &'static [u16], Kind)> {
    FAMILIES.iter().find(|f| f.0 == name)
}

// ---- validation helpers ---------------------------------------------------

fn is_hex(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Theme folder names: `[a-z0-9-]{1,40}`.
pub fn valid_name(s: &str) -> bool {
    (1..=40).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Font file names inside a theme's `fonts/` folder.
pub fn valid_font_file(s: &str) -> bool {
    s.strip_suffix(".woff2").is_some_and(|stem| {
        (1..=100).contains(&stem.len())
            && stem
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end]
        .iter()
        .filter(|b| **b == b'\n')
        .count()
        + 1
}

/// 1-based line of `key =` inside `[section]` (top level when `section` is empty).
fn key_line(src: &str, section: &str, key: &str) -> Option<usize> {
    let mut current = "";
    for (i, l) in src.lines().enumerate() {
        let t = l.trim();
        if let Some(h) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            current = h.trim();
            continue;
        }
        if current == section
            && t.strip_prefix(key)
                .is_some_and(|rest| rest.trim_start().starts_with('='))
        {
            return Some(i + 1);
        }
    }
    None
}

fn section_line(src: &str, section: &str) -> Option<usize> {
    src.lines()
        .position(|l| l.trim() == format!("[{section}]"))
        .map(|i| i + 1)
}

struct Ctx<'a> {
    file: PathBuf,
    src: &'a str,
    out: Vec<Diagnostic>,
}

impl Ctx<'_> {
    fn err(&mut self, line: Option<usize>, message: impl Into<String>) {
        self.out.push(Diagnostic {
            file: self.file.clone(),
            line,
            message: message.into(),
        });
    }

    fn token(&mut self, section: &str, key: &str, v: &Option<String>) -> Option<String> {
        match v {
            None => {
                let line = section_line(self.src, section);
                self.err(line, format!("missing `{key}` in [{section}]"));
                None
            }
            Some(s) if is_hex(s) => Some(s.clone()),
            Some(_) => {
                let line = key_line(self.src, section, key);
                self.err(line, format!("{section}.{key} must be a #rrggbb colour"));
                None
            }
        }
    }

    fn colours(&mut self, section: &str, raw: &RawColours) -> Option<Colours> {
        let before = self.out.len();
        let c = Colours {
            ground: self
                .token(section, "ground", &raw.ground)
                .unwrap_or_default(),
            surface: self
                .token(section, "surface", &raw.surface)
                .unwrap_or_default(),
            raised: self
                .token(section, "raised", &raw.raised)
                .unwrap_or_default(),
            line: self.token(section, "line", &raw.line).unwrap_or_default(),
            text: self.token(section, "text", &raw.text).unwrap_or_default(),
            muted: self.token(section, "muted", &raw.muted).unwrap_or_default(),
            accent: self
                .token(section, "accent", &raw.accent)
                .unwrap_or_default(),
            on_accent: self
                .token(section, "on_accent", &raw.on_accent)
                .unwrap_or_default(),
            xp: self.token(section, "xp", &raw.xp).unwrap_or_default(),
            pass: self.token(section, "pass", &raw.pass).unwrap_or_default(),
            fail: self.token(section, "fail", &raw.fail).unwrap_or_default(),
        };
        (self.out.len() == before).then_some(c)
    }

    fn code(&mut self, section: &str, raw: &RawCode, defaults: CodeColours) -> CodeColours {
        let mut pick = |key: &str, v: &Option<String>, d: String| match v {
            None => d,
            Some(s) if is_hex(s) => s.clone(),
            Some(_) => {
                let line = key_line(self.src, section, key);
                self.err(line, format!("{section}.{key} must be a #rrggbb colour"));
                d
            }
        };
        CodeColours {
            keyword: pick("keyword", &raw.keyword, defaults.keyword),
            string: pick("string", &raw.string, defaults.string),
            number: pick("number", &raw.number, defaults.number),
            comment: pick("comment", &raw.comment, defaults.comment),
            def: pick("def", &raw.def, defaults.def),
            builtin: pick("builtin", &raw.builtin, defaults.builtin),
            operator: pick("operator", &raw.operator, defaults.operator),
        }
    }

    fn font(&mut self, key: &str, v: &Option<String>) -> FontRef {
        let line = key_line(self.src, "fonts", key);
        let Some(s) = v else {
            self.err(
                section_line(self.src, "fonts"),
                format!("missing `{key}` in [fonts]"),
            );
            return FontRef::System;
        };
        if s.eq_ignore_ascii_case("system") {
            return FontRef::System;
        }
        if let Some(file) = s.strip_prefix("fonts/") {
            if valid_font_file(file) {
                return FontRef::File(s.clone());
            }
            self.err(
                line,
                format!("fonts.{key} must be fonts/<name>.woff2 (letters, digits, - and _ only)"),
            );
            return FontRef::System;
        }
        if family(s).is_some() {
            return FontRef::Builtin(s.clone());
        }
        let known: Vec<&str> = FAMILIES.iter().map(|f| f.0).collect();
        self.err(
            line,
            format!(
                "fonts.{key} is not a built-in family or fonts/<name>.woff2 file (built-ins: system, {})",
                known.join(", ")
            ),
        );
        FontRef::System
    }
}

fn default_code(mode: Mode) -> CodeColours {
    let c = |k, s, n, m, d, b, o| CodeColours {
        keyword: k,
        string: s,
        number: n,
        comment: m,
        def: d,
        builtin: b,
        operator: o,
    };
    let h = |s: &str| s.to_string();
    match mode {
        Mode::Light => c(
            h("#6D28D9"),
            h("#15803D"),
            h("#B45309"),
            h("#6B7280"),
            h("#1D4ED8"),
            h("#0E7490"),
            h("#6D28D9"),
        ),
        Mode::Dark | Mode::Both => c(
            h("#9C8CFF"),
            h("#A8E6A1"),
            h("#FF9E64"),
            h("#8A92AD"),
            h("#7DCFFF"),
            h("#7DCFFF"),
            h("#9C8CFF"),
        ),
    }
}

/// Parses and validates `src` as the theme called `name` (the folder name).
pub fn parse_theme(name: &str, src: &str) -> Result<Theme, Vec<Diagnostic>> {
    let file = PathBuf::from(format!("themes/{name}/theme.toml"));
    let mut cx = Ctx {
        file,
        src,
        out: Vec::new(),
    };
    if !valid_name(name) {
        cx.err(
            None,
            "theme names use only a-z, 0-9 and - (1 to 40 characters)",
        );
        return Err(cx.out);
    }
    if src.len() > MAX_THEME_BYTES {
        cx.err(None, "theme.toml is larger than 64 KB");
        return Err(cx.out);
    }
    let raw: RawTheme = match toml::from_str(src) {
        Ok(r) => r,
        Err(e) => {
            let line = e.span().map(|s| line_of(src, s.start));
            cx.err(line, e.message().to_string());
            return Err(cx.out);
        }
    };

    if raw.name.trim().is_empty() || raw.name.trim().chars().count() > 60 {
        cx.err(key_line(src, "", "name"), "name must be 1 to 60 characters");
    }
    let radius = raw.radius.unwrap_or(12);
    if radius > 32 {
        cx.err(
            key_line(src, "", "radius"),
            "radius must be between 0 and 32",
        );
    }

    let colours = match &raw.colours {
        Some(c) => cx.colours("colours", c),
        None => {
            cx.err(None, "missing [colours] table");
            None
        }
    };
    let colours_dark = match (&raw.colours_dark, raw.mode) {
        (Some(c), Mode::Both) => cx.colours("colours_dark", c),
        (Some(_), _) => {
            cx.err(
                section_line(src, "colours_dark"),
                "[colours_dark] only applies when mode = \"both\"",
            );
            None
        }
        (None, Mode::Both) => {
            cx.err(None, "mode = \"both\" needs a [colours_dark] table");
            None
        }
        (None, _) => None,
    };
    let code_mode = if raw.mode == Mode::Dark {
        Mode::Dark
    } else {
        Mode::Light
    };
    let code = match &raw.code {
        Some(c) => cx.code("code", c, default_code(code_mode)),
        None => default_code(code_mode),
    };
    let code_dark = match (&raw.code_dark, raw.mode) {
        (Some(c), Mode::Both) => Some(cx.code("code_dark", c, default_code(Mode::Dark))),
        (Some(_), _) => {
            cx.err(
                section_line(src, "code_dark"),
                "[code_dark] only applies when mode = \"both\"",
            );
            None
        }
        (None, Mode::Both) => Some(default_code(Mode::Dark)),
        (None, _) => None,
    };
    let fonts = match &raw.fonts {
        Some(f) => Fonts {
            display: cx.font("display", &f.display),
            body: cx.font("body", &f.body),
            mono: cx.font("mono", &f.mono),
        },
        None => {
            cx.err(None, "missing [fonts] table");
            Fonts {
                display: FontRef::System,
                body: FontRef::System,
                mono: FontRef::System,
            }
        }
    };

    match colours {
        Some(colours) if cx.out.is_empty() => Ok(Theme {
            name: name.to_string(),
            display_name: raw.name.trim().to_string(),
            mode: raw.mode,
            colours,
            colours_dark,
            code,
            code_dark,
            fonts,
            radius,
            game: raw.game.unwrap_or(false),
            logo: None,
        }),
        _ => Err(cx.out),
    }
}

// ---- contrast -------------------------------------------------------------

fn luminance(hex: &str) -> f64 {
    let ch = |i: usize| {
        let v = u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0) as f64 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(1) + 0.7152 * ch(3) + 0.0722 * ch(5)
}

/// `color-mix(in srgb, a p, b)` for `p` in 0..=1: each sRGB channel mixed
/// linearly, as the browser does for the shades style.css derives.
pub fn mix(a: &str, p: f64, b: &str) -> String {
    let ch = |h: &str, i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64;
    let c = |i| (ch(a, i) * p + ch(b, i) * (1.0 - p)).round() as u8;
    format!("#{:02X}{:02X}{:02X}", c(1), c(3), c(5))
}

/// WCAG 2.x contrast ratio between two `#rrggbb` colours.
pub fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Share of a status colour in the tints behind tags, outcomes and the
/// continue banner (`--pass-tint` and friends in web/style.css).
pub const STATUS_TINT: f64 = 0.14;
/// Share of `--text` (over `--muted`) in the continue banner's meta line.
pub const CONTINUE_META_TEXT: f64 = 0.75;

/// WCAG AA for text (1.4.3).
const TEXT_MIN: f64 = 4.5;
/// WCAG AA for icons, ticks and other graphics (1.4.11).
const GRAPHIC_MIN: f64 = 3.0;

/// A foreground/background pair web/style.css renders.
pub struct RenderedPair {
    /// Names both tokens, then what the pair is used for.
    pub what: String,
    pub fg: String,
    pub bg: String,
    pub min: f64,
}

/// Every text and graphic pair web/style.css renders from one colour set and
/// its code colours. Keep this list in step with style.css. A graphic pair
/// already covered by the same text pair is listed once, at 4.5:1.
pub fn rendered_pairs(c: &Colours, k: &CodeColours) -> Vec<RenderedPair> {
    let tint = |x: &str| mix(x, STATUS_TINT, &c.surface);
    let p = |what: &str, fg: &str, bg: &str, min: f64| RenderedPair {
        what: what.to_string(),
        fg: fg.to_string(),
        bg: bg.to_string(),
        min,
    };
    let meta = mix(&c.text, CONTINUE_META_TEXT, &c.muted);
    let (t, g) = (TEXT_MIN, GRAPHIC_MIN);
    vec![
        p("text on ground", &c.text, &c.ground, t),
        p("text on surface", &c.text, &c.surface, t),
        p("text on raised", &c.text, &c.raised, t),
        p(
            "text on pass tint (outcomes, tags)",
            &c.text,
            &tint(&c.pass),
            t,
        ),
        p(
            "text on fail tint (outcomes, tags)",
            &c.text,
            &tint(&c.fail),
            t,
        ),
        p(
            "text on xp tint (continue banner)",
            &c.text,
            &tint(&c.xp),
            t,
        ),
        p("text on accent tint (tags)", &c.text, &tint(&c.accent), t),
        p(
            "text/muted mix on xp tint (continue meta)",
            &meta,
            &tint(&c.xp),
            t,
        ),
        p("muted on ground", &c.muted, &c.ground, t),
        p("muted on surface", &c.muted, &c.surface, t),
        p("muted on raised", &c.muted, &c.raised, t),
        p(
            "muted on pass tint (finished chapter project)",
            &c.muted,
            &tint(&c.pass),
            t,
        ),
        p(
            "accent on ground (links, strip star)",
            &c.accent,
            &c.ground,
            t,
        ),
        p("accent on surface (links)", &c.accent, &c.surface, t),
        p("accent on raised (badge)", &c.accent, &c.raised, t),
        p("fail on ground (errors)", &c.fail, &c.ground, t),
        p(
            "fail on surface (errors, again count, fail disc, streak dot)",
            &c.fail,
            &c.surface,
            t,
        ),
        p(
            "pass on surface (mastered count, tick)",
            &c.pass,
            &c.surface,
            t,
        ),
        p(
            "xp on surface (you'll use label, level ring)",
            &c.xp,
            &c.surface,
            t,
        ),
        p("on_accent on accent", &c.on_accent, &c.accent, t),
        p(
            "ground on xp (level badge, pass-moment XP, tile)",
            &c.ground,
            &c.xp,
            t,
        ),
        p("ground on accent (module tile)", &c.ground, &c.accent, t),
        p("ground on code def (module tile)", &c.ground, &k.def, t),
        p(
            "ground on code string (module tile)",
            &c.ground,
            &k.string,
            t,
        ),
        p(
            "ground on code number (module tile)",
            &c.ground,
            &k.number,
            t,
        ),
        p("pass on pass tint (ticks)", &c.pass, &tint(&c.pass), g),
        p("fail on fail tint (ticks)", &c.fail, &tint(&c.fail), g),
        p("fail on raised (flame)", &c.fail, &c.raised, g),
        p("ground on pass (goal mark)", &c.ground, &c.pass, g),
        p("ground on fail (goal mark)", &c.ground, &c.fail, g),
        p("pass on ground (done strip segment)", &c.pass, &c.ground, g),
    ]
}

/// Every rendered pair below its threshold (4.5:1 for text, 3:1 for
/// graphics), code colours and comments included, for the light set and,
/// in `both` mode, the dark set (prefixed "dark ").
pub fn contrast_warnings(t: &Theme) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |set: &str, what: &str, a: &str, b: &str, min: f64| {
        let r = contrast(a, b);
        if r < min {
            out.push(format!(
                "{set}{what}: {a} on {b} is {r:.2}:1, below {min}:1"
            ));
        }
    };
    let sets = [
        ("", Some(&t.colours), Some(&t.code)),
        ("dark ", t.colours_dark.as_ref(), t.code_dark.as_ref()),
    ];
    for (set, c, k) in sets {
        let (Some(c), Some(k)) = (c, k) else { continue };
        for p in rendered_pairs(c, k) {
            check(set, &p.what, &p.fg, &p.bg, p.min);
        }
        for (n, v) in [
            ("keyword", &k.keyword),
            ("string", &k.string),
            ("number", &k.number),
            ("comment", &k.comment),
            ("def", &k.def),
            ("builtin", &k.builtin),
            ("operator", &k.operator),
        ] {
            check(
                set,
                &format!("code {n} on surface"),
                v,
                &c.surface,
                TEXT_MIN,
            );
        }
    }
    out
}

// ---- CSS ------------------------------------------------------------------

fn font_stack(f: &FontRef, theme: &Theme, role: &str, mono: bool) -> String {
    let generic = if mono {
        "ui-monospace, Menlo, Consolas, monospace"
    } else {
        "system-ui, -apple-system, \"Segoe UI\", sans-serif"
    };
    match f {
        FontRef::System => generic.to_string(),
        FontRef::Builtin(n) => {
            let fallback = match family(n).map(|f| f.3) {
                Some(Kind::Serif) => "Georgia, serif",
                Some(Kind::Mono) => "ui-monospace, Menlo, Consolas, monospace",
                _ => generic,
            };
            format!("\"{n}\", {fallback}")
        }
        FontRef::File(_) => format!("\"{}-{role}\", {generic}", theme.name),
    }
}

fn colour_vars(c: &Colours, out: &mut String, indent: &str) {
    for (k, v) in [
        ("ground", &c.ground),
        ("surface", &c.surface),
        ("raised", &c.raised),
        ("line", &c.line),
        ("text", &c.text),
        ("muted", &c.muted),
        ("accent", &c.accent),
        ("on-accent", &c.on_accent),
        ("xp", &c.xp),
        ("pass", &c.pass),
        ("fail", &c.fail),
    ] {
        let _ = writeln!(out, "{indent}--{k}: {v};");
    }
}

fn code_vars(k: &CodeColours, out: &mut String, indent: &str) {
    for (n, v) in [
        ("keyword", &k.keyword),
        ("string", &k.string),
        ("number", &k.number),
        ("comment", &k.comment),
        ("def", &k.def),
        ("builtin", &k.builtin),
        ("operator", &k.operator),
    ] {
        let _ = writeln!(out, "{indent}--code-{n}: {v};");
    }
}

/// The stylesheet for `t`: `@font-face` rules, then the `:root` variables.
pub fn render_css(t: &Theme) -> String {
    let mut css = String::new();
    let mut done: Vec<&str> = Vec::new();
    for (role, f) in [
        ("display", &t.fonts.display),
        ("body", &t.fonts.body),
        ("mono", &t.fonts.mono),
    ] {
        match f {
            FontRef::Builtin(n) => {
                if done.contains(&n.as_str()) {
                    continue;
                }
                done.push(n);
                if let Some((_, slug, weights, _)) = family(n) {
                    for w in *weights {
                        let _ = writeln!(
                            css,
                            "@font-face {{ font-family: \"{n}\"; font-weight: {w}; font-style: normal; font-display: swap; src: url(/vendor/fonts/{slug}-latin-{w}-normal.woff2) format(\"woff2\"); }}"
                        );
                    }
                }
            }
            FontRef::File(path) => {
                let _ = writeln!(
                    css,
                    "@font-face {{ font-family: \"{}-{role}\"; font-weight: 100 900; font-style: normal; font-display: swap; src: url(/theme-assets/{}/{path}) format(\"woff2\"); }}",
                    t.name, t.name
                );
            }
            FontRef::System => {}
        }
    }
    css.push_str(":root {\n");
    let scheme = match t.mode {
        Mode::Dark => "dark",
        Mode::Light => "light",
        Mode::Both => "light dark",
    };
    let _ = writeln!(css, "  color-scheme: {scheme};");
    colour_vars(&t.colours, &mut css, "  ");
    code_vars(&t.code, &mut css, "  ");
    let _ = writeln!(
        css,
        "  --font-display: {};",
        font_stack(&t.fonts.display, t, "display", false)
    );
    let _ = writeln!(
        css,
        "  --font-body: {};",
        font_stack(&t.fonts.body, t, "body", false)
    );
    let _ = writeln!(
        css,
        "  --font-mono: {};",
        font_stack(&t.fonts.mono, t, "mono", true)
    );
    let _ = writeln!(css, "  --radius: {}px;", t.radius);
    css.push_str("}\n");
    if let (Mode::Both, Some(d)) = (t.mode, &t.colours_dark) {
        css.push_str("@media (prefers-color-scheme: dark) {\n  :root {\n");
        colour_vars(d, &mut css, "    ");
        if let Some(k) = &t.code_dark {
            code_vars(k, &mut css, "    ");
        }
        css.push_str("  }\n}\n");
    }
    css
}
