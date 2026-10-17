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

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fonts {
    pub display: FontRef,
    pub body: FontRef,
    pub mono: FontRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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

    fn is_builtin(name: &str) -> bool {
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
        for f in [&t.fonts.display, &t.fonts.body, &t.fonts.mono] {
            if let FontRef::File(p) = f {
                if !dir.join(p).is_file() {
                    bail!("themes/{name}/{p} does not exist");
                }
            }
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
