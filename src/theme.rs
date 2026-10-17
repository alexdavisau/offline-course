//! Themes: parsing, validation, CSS rendering and the on-disk store.
//!
//! Built-in themes are embedded from `themes/`. User themes live at
//! `{data_dir}/themes/<name>/theme.toml` (plus `logo.png|webp` and
//! `fonts/*.woff2`); the active one is `theme = "<name>"` in
//! `{data_dir}/config.toml`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};

use crate::diag::Diagnostic;

#[derive(RustEmbed)]
#[folder = "themes/"]
struct Builtins;

const MAX_THEME_BYTES: usize = 64 * 1024;
const DEFAULT_THEME: &str = "arcade";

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

    if raw.name.trim().is_empty() || raw.name.len() > 60 {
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

/// WCAG 2.x contrast ratio between two `#rrggbb` colours.
pub fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Pairs that fall below WCAG AA (4.5:1; comments need only 3:1).
pub fn contrast_warnings(t: &Theme) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |set: &str, what: &str, a: &str, b: &str, min: f64| {
        let r = contrast(a, b);
        if r < min {
            out.push(format!("{set}{what} is {r:.2}:1, below {min}:1"));
        }
    };
    let sets = [("", Some(&t.colours)), ("dark ", t.colours_dark.as_ref())];
    for (set, c) in sets {
        let Some(c) = c else { continue };
        check(set, "text on ground", &c.text, &c.ground, 4.5);
        check(set, "text on surface", &c.text, &c.surface, 4.5);
        check(set, "muted on surface", &c.muted, &c.surface, 4.5);
        check(set, "on_accent on accent", &c.on_accent, &c.accent, 4.5);
    }
    let mut code_check = |set: &str, k: &CodeColours, surface: &str| {
        for (n, v) in [
            ("keyword", &k.keyword),
            ("string", &k.string),
            ("number", &k.number),
            ("comment", &k.comment),
            ("def", &k.def),
            ("builtin", &k.builtin),
            ("operator", &k.operator),
        ] {
            check(set, &format!("code {n} on surface"), v, surface, 4.5);
        }
    };
    code_check("", &t.code, &t.colours.surface);
    if let (Some(k), Some(c)) = (&t.code_dark, &t.colours_dark) {
        code_check("dark ", k, &c.surface);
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

// ---- store ----------------------------------------------------------------

pub struct ThemeStore {
    data_dir: PathBuf,
}

impl ThemeStore {
    pub fn new(data_dir: &Path) -> Self {
        Self {
            data_dir: data_dir.to_path_buf(),
        }
    }

    fn user_dir(&self, name: &str) -> PathBuf {
        self.data_dir.join("themes").join(name)
    }

    fn builtin_names() -> Vec<String> {
        let mut v: Vec<String> = Builtins::iter()
            .filter_map(|p| p.strip_suffix("/theme.toml").map(str::to_string))
            .collect();
        v.sort();
        v
    }

    /// Whether `name` is a built-in theme (and so cannot be saved over).
    pub fn is_builtin(name: &str) -> bool {
        Builtins::get(&format!("{name}/theme.toml")).is_some()
    }

    /// All themes, built-ins first, then user themes by name. Broken themes are
    /// listed with their first problem rather than hidden.
    pub fn list(&self) -> Vec<ThemeSummary> {
        let mut out = Vec::new();
        for n in Self::builtin_names() {
            out.push(self.summary(&n, true));
        }
        let mut users: Vec<String> = std::fs::read_dir(self.data_dir.join("themes"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| !Self::is_builtin(n))
            .collect();
        users.sort();
        for n in users {
            out.push(self.summary(&n, false));
        }
        out
    }

    fn summary(&self, name: &str, builtin: bool) -> ThemeSummary {
        match self.get(name) {
            Ok(t) => ThemeSummary {
                name: name.to_string(),
                display_name: t.display_name,
                builtin,
                error: None,
            },
            Err(e) => ThemeSummary {
                name: name.to_string(),
                display_name: name.to_string(),
                builtin,
                error: Some(e.to_string()),
            },
        }
    }

    /// A built-in (user folders cannot shadow built-in names) or user theme.
    pub fn get(&self, name: &str) -> anyhow::Result<Theme> {
        if !valid_name(name) {
            bail!("invalid theme name");
        }
        if let Some(f) = Builtins::get(&format!("{name}/theme.toml")) {
            let src = std::str::from_utf8(&f.data)?;
            return parse_theme(name, src).map_err(join_diags);
        }
        let dir = self.user_dir(name);
        let path = dir.join("theme.toml");
        let meta = std::fs::metadata(&path).map_err(|_| anyhow!("no theme called {name}"))?;
        if meta.len() as usize > MAX_THEME_BYTES {
            bail!("themes/{name}/theme.toml is larger than 64 KB");
        }
        let src = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let mut t = parse_theme(name, &src).map_err(join_diags)?;
        if let Some(p) = missing_font(&t, |p| dir.join(p).is_file()) {
            bail!("themes/{name}/{p} does not exist");
        }
        t.logo = ["logo.png", "logo.webp"]
            .into_iter()
            .find(|f| is_regular(&dir.join(f)))
            .map(str::to_string);
        Ok(t)
    }

    /// The configured theme; any problem falls back to the built-in `arcade`.
    pub fn active(&self) -> Theme {
        self.configured()
            .and_then(|n| self.get(&n).ok())
            .or_else(|| self.get(DEFAULT_THEME).ok())
            .expect("the built-in arcade theme is valid (checked by tests)")
    }

    fn configured(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.data_dir.join("config.toml")).ok()?;
        let table: toml::Table = text.parse().ok()?;
        table.get("theme")?.as_str().map(str::to_string)
    }

    pub fn set_active(&self, name: &str) -> anyhow::Result<()> {
        self.get(name)?;
        let path = self.data_dir.join("config.toml");
        let mut table: toml::Table = match std::fs::read_to_string(&path) {
            Ok(text) => text.parse().context("config.toml is not valid TOML")?,
            Err(_) => toml::Table::new(),
        };
        table.insert("theme".into(), toml::Value::String(name.to_string()));
        std::fs::create_dir_all(&self.data_dir)?;
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, toml::to_string(&table)?)?;
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Path of a user theme's logo or font file, if it exists as a regular file.
    pub fn asset_path(&self, name: &str, rel: &str) -> Option<PathBuf> {
        if !valid_name(name) || Self::is_builtin(name) {
            return None;
        }
        let dir = self.user_dir(name).canonicalize().ok()?;
        let p = dir.join(rel);
        if !is_regular(&p) {
            return None;
        }
        // Resolve every component: a symlinked `fonts/` must not escape the theme.
        let real = p.canonicalize().ok()?;
        real.starts_with(&dir).then_some(real)
    }
}

/// The first `fonts/<file>.woff2` the theme names that `exists` rejects.
fn missing_font(t: &Theme, exists: impl Fn(&str) -> bool) -> Option<String> {
    [&t.fonts.display, &t.fonts.body, &t.fonts.mono]
        .into_iter()
        .find_map(|f| match f {
            FontRef::File(p) if !exists(p) => Some(p.clone()),
            _ => None,
        })
}

/// A regular file, not a symlink: assets must live inside the theme folder.
fn is_regular(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file())
}

fn join_diags(d: Vec<Diagnostic>) -> anyhow::Error {
    anyhow!(d
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("; "))
}

// ---- store: saving, uploads, export and import ----------------------------

pub const MAX_LOGO_BYTES: usize = 512 * 1024;
pub const MAX_FONT_BYTES: usize = 1024 * 1024;
/// More fonts than a theme can name (three roles) leaves room for spares.
const MAX_IMPORT_FONTS: usize = 6;

/// Why a change to the store was refused.
#[derive(Debug)]
pub enum StoreError {
    /// The name belongs to a built-in theme, which is read-only.
    Builtin(String),
    NotFound(String),
    Exists(String),
    /// The theme.toml did not validate; one message per problem.
    Invalid(Vec<String>),
    /// An upload or import that is the wrong kind of file or badly named.
    Rejected(String),
    TooLarge(String),
    Io(anyhow::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::Builtin(n) => write!(f, "{n} is a built-in theme and cannot be changed"),
            StoreError::NotFound(n) => write!(f, "No user theme called {n}"),
            StoreError::Exists(n) => write!(f, "A theme called {n} already exists"),
            StoreError::Invalid(d) => write!(f, "{}", d.join("; ")),
            StoreError::Rejected(m) | StoreError::TooLarge(m) => write!(f, "{m}"),
            StoreError::Io(e) => write!(f, "{e:#}"),
        }
    }
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e.into())
    }
}

/// One theme as a single JSON document: the TOML, plus its logo and the
/// fonts it names as base64. Export writes it; import reads it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeExport {
    pub name: String,
    pub toml: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<ExportLogo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fonts: Vec<ExportFont>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportLogo {
    /// `image/png` or `image/webp`.
    #[serde(rename = "type")]
    pub kind: String,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportFont {
    pub file: String,
    pub data: String,
}

/// The logo's file name and media type, from its magic bytes. Only PNG and
/// WebP are accepted: SVG can carry script.
pub fn check_logo(bytes: &[u8]) -> Result<(&'static str, &'static str), StoreError> {
    if bytes.len() > MAX_LOGO_BYTES {
        return Err(StoreError::TooLarge("logos are limited to 512 KB".into()));
    }
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Ok(("logo.png", "image/png"));
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Ok(("logo.webp", "image/webp"));
    }
    Err(StoreError::Rejected(
        "logos must be PNG or WebP images".into(),
    ))
}

/// A font upload: a `[A-Za-z0-9_-]+.woff2` name and WOFF2 bytes.
pub fn check_font(file: &str, bytes: &[u8]) -> Result<(), StoreError> {
    if !valid_font_file(file) {
        return Err(StoreError::Rejected(
            "font files are named <letters, digits, - or _>.woff2".into(),
        ));
    }
    if bytes.len() > MAX_FONT_BYTES {
        return Err(StoreError::TooLarge("fonts are limited to 1 MB".into()));
    }
    if !bytes.starts_with(b"wOF2") {
        return Err(StoreError::Rejected(format!("{file} is not a WOFF2 font")));
    }
    Ok(())
}

/// Writes through a fresh temporary file and a rename, so a reader never
/// sees half a file and an existing symlink is replaced, never followed.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let tmp = path.with_file_name(format!(".tmp-{}", uuid::Uuid::new_v4()));
    let result = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .and_then(|mut f| f.write_all(bytes))
        .and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// A real `fonts/` folder inside `dir`: never a symlink out of the theme.
fn fonts_dir(dir: &Path) -> Result<PathBuf, StoreError> {
    let fonts = dir.join("fonts");
    if !fonts.exists() {
        std::fs::create_dir(&fonts)?;
    }
    if !std::fs::symlink_metadata(&fonts).is_ok_and(|m| m.is_dir()) {
        return Err(StoreError::Rejected(
            "the theme's fonts folder is not a plain folder".into(),
        ));
    }
    Ok(fonts)
}

fn decode_field(what: &str, data: &str) -> Result<Vec<u8>, StoreError> {
    crate::base64::decode(data)
        .ok_or_else(|| StoreError::Rejected(format!("{what} is not valid base64")))
}

impl ThemeStore {
    /// A name a user theme may take: valid and not a built-in.
    fn writable_name(name: &str) -> Result<(), StoreError> {
        if !valid_name(name) {
            return Err(StoreError::Rejected(
                "theme names use only a-z, 0-9 and - (1 to 40 characters)".into(),
            ));
        }
        if Self::is_builtin(name) {
            return Err(StoreError::Builtin(name.to_string()));
        }
        Ok(())
    }

    /// The folder of an existing user theme.
    fn existing_user_dir(&self, name: &str) -> Result<PathBuf, StoreError> {
        Self::writable_name(name)?;
        let dir = self.user_dir(name);
        if !dir.join("theme.toml").is_file() {
            return Err(StoreError::NotFound(name.to_string()));
        }
        Ok(dir)
    }

    /// The theme.toml text of a built-in or user theme.
    pub fn source(&self, name: &str) -> anyhow::Result<String> {
        if !valid_name(name) {
            bail!("invalid theme name");
        }
        if let Some(f) = Builtins::get(&format!("{name}/theme.toml")) {
            return Ok(String::from_utf8(f.data.into_owned())?);
        }
        let path = self.user_dir(name).join("theme.toml");
        let meta = std::fs::metadata(&path).map_err(|_| anyhow!("no theme called {name}"))?;
        if meta.len() as usize > MAX_THEME_BYTES {
            bail!("themes/{name}/theme.toml is larger than 64 KB");
        }
        Ok(std::fs::read_to_string(path)?)
    }

    /// Validates `src` as theme `name` without saving: the TOML rules, plus
    /// every `fonts/<file>` it names must already be uploaded.
    pub fn check(&self, name: &str, src: &str) -> Result<Theme, Vec<String>> {
        let t = parse_theme(name, src)
            .map_err(|d| d.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        let dir = self.user_dir(name);
        match missing_font(&t, |p| is_regular(&dir.join(p))) {
            Some(p) => Err(vec![format!(
                "themes/{name}/theme.toml: {p} has not been uploaded"
            )]),
            None => Ok(t),
        }
    }

    /// Creates or replaces a user theme's theme.toml.
    pub fn save(&self, name: &str, src: &str) -> Result<Theme, StoreError> {
        Self::writable_name(name)?;
        self.check(name, src).map_err(StoreError::Invalid)?;
        let dir = self.user_dir(name);
        std::fs::create_dir_all(&dir)?;
        write_atomic(&dir.join("theme.toml"), src.as_bytes())?;
        self.get(name)
            .map_err(|e| StoreError::Invalid(vec![e.to_string()]))
    }

    /// Stores a PNG or WebP logo, replacing any logo of the other kind.
    pub fn upload_logo(&self, name: &str, bytes: &[u8]) -> Result<(), StoreError> {
        let dir = self.existing_user_dir(name)?;
        let (file, _) = check_logo(bytes)?;
        write_atomic(&dir.join(file), bytes)?;
        for other in ["logo.png", "logo.webp"] {
            if other != file && is_regular(&dir.join(other)) {
                std::fs::remove_file(dir.join(other))?;
            }
        }
        Ok(())
    }

    /// Stores `fonts/<file>` in a user theme.
    pub fn upload_font(&self, name: &str, file: &str, bytes: &[u8]) -> Result<(), StoreError> {
        let dir = self.existing_user_dir(name)?;
        check_font(file, bytes)?;
        write_atomic(&fonts_dir(&dir)?.join(file), bytes)?;
        Ok(())
    }

    /// The theme as one document: its TOML, logo and the fonts it names.
    pub fn export(&self, name: &str) -> Result<ThemeExport, StoreError> {
        let toml = self
            .source(name)
            .map_err(|_| StoreError::NotFound(name.to_string()))?;
        let t = self
            .get(name)
            .map_err(|e| StoreError::Invalid(vec![e.to_string()]))?;
        let read = |rel: &str| -> Result<Vec<u8>, StoreError> {
            let p = self
                .asset_path(name, rel)
                .ok_or_else(|| StoreError::NotFound(format!("{name}/{rel}")))?;
            Ok(std::fs::read(p)?)
        };
        let logo = match &t.logo {
            Some(file) => {
                let bytes = read(file)?;
                let (_, kind) = check_logo(&bytes)?;
                Some(ExportLogo {
                    kind: kind.to_string(),
                    data: crate::base64::encode(&bytes),
                })
            }
            None => None,
        };
        let mut fonts: Vec<ExportFont> = Vec::new();
        for f in [&t.fonts.display, &t.fonts.body, &t.fonts.mono] {
            if let FontRef::File(rel) = f {
                let file = rel.trim_start_matches("fonts/").to_string();
                if fonts.iter().any(|x| x.file == file) {
                    continue;
                }
                let data = crate::base64::encode(&read(rel)?);
                fonts.push(ExportFont { file, data });
            }
        }
        Ok(ThemeExport {
            name: name.to_string(),
            toml,
            logo,
            fonts,
        })
    }

    /// Creates a new user theme from an export. Everything is checked as the
    /// individual save and uploads check it, before anything is written.
    pub fn import(&self, doc: &ThemeExport) -> Result<Theme, StoreError> {
        let name = doc.name.as_str();
        Self::writable_name(name)?;
        if self.user_dir(name).exists() {
            return Err(StoreError::Exists(name.to_string()));
        }
        let t = parse_theme(name, &doc.toml)
            .map_err(|d| StoreError::Invalid(d.iter().map(ToString::to_string).collect()))?;
        let logo = match &doc.logo {
            Some(l) => {
                let bytes = decode_field("the logo", &l.data)?;
                let (file, kind) = check_logo(&bytes)?;
                if kind != l.kind {
                    return Err(StoreError::Rejected(format!(
                        "the logo is {kind}, not {}",
                        l.kind
                    )));
                }
                Some((file, bytes))
            }
            None => None,
        };
        if doc.fonts.len() > MAX_IMPORT_FONTS {
            return Err(StoreError::Rejected(format!(
                "a theme carries at most {MAX_IMPORT_FONTS} fonts"
            )));
        }
        let mut fonts: Vec<(&str, Vec<u8>)> = Vec::new();
        for f in &doc.fonts {
            let bytes = decode_field(&f.file, &f.data)?;
            check_font(&f.file, &bytes)?;
            if fonts.iter().any(|(n, _)| *n == f.file) {
                return Err(StoreError::Rejected(format!("{} appears twice", f.file)));
            }
            fonts.push((&f.file, bytes));
        }
        let provided = |p: &str| fonts.iter().any(|(n, _)| format!("fonts/{n}") == p);
        if let Some(p) = missing_font(&t, provided) {
            return Err(StoreError::Invalid(vec![format!(
                "themes/{name}/theme.toml: {p} is not in the import"
            )]));
        }

        // Build the folder beside the store, then move it into place whole.
        std::fs::create_dir_all(self.data_dir.join("themes"))?;
        let staging = self
            .data_dir
            .join(format!(".theme-import-{}", uuid::Uuid::new_v4()));
        let built = (|| -> std::io::Result<()> {
            std::fs::create_dir(&staging)?;
            std::fs::write(staging.join("theme.toml"), &doc.toml)?;
            if let Some((file, bytes)) = &logo {
                std::fs::write(staging.join(file), bytes)?;
            }
            if !fonts.is_empty() {
                std::fs::create_dir(staging.join("fonts"))?;
            }
            for (file, bytes) in &fonts {
                std::fs::write(staging.join("fonts").join(file), bytes)?;
            }
            std::fs::rename(&staging, self.user_dir(name))
        })();
        if let Err(e) = built {
            let _ = std::fs::remove_dir_all(&staging);
            if self.user_dir(name).exists() {
                return Err(StoreError::Exists(name.to_string()));
            }
            return Err(e.into());
        }
        self.get(name)
            .map_err(|e| StoreError::Invalid(vec![e.to_string()]))
    }
}
