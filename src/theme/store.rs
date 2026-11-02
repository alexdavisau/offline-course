//! The theme store. Built-in themes are embedded from `themes/`. User themes
//! live at `{data_dir}/themes/<name>/theme.toml` (plus `logo.png|webp` and
//! `fonts/*.woff2`); the active one is `theme = "<name>"` in
//! `{data_dir}/config.toml`. Saving, uploads, export and import live here too.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};

use super::{
    key_line, parse_theme, valid_font_file, valid_name, FontRef, Theme, ThemeSummary,
    MAX_THEME_BYTES,
};
use crate::diag::Diagnostic;
use crate::image::{contained_file, is_regular, ImageKind};

#[derive(RustEmbed)]
#[folder = "themes/"]
struct Builtins;

const DEFAULT_THEME: &str = "arcade";

/// Words under `/api/themes/` that are routes, so no theme may take them.
pub const RESERVED_NAMES: &[&str] = &["active", "import"];

/// Staging folders older than this belong to an import that died midway.
const STALE_STAGING: std::time::Duration = std::time::Duration::from_secs(10 * 60);
const STAGING_PREFIX: &str = ".theme-import-";

// ---- store ----------------------------------------------------------------

pub struct ThemeStore {
    data_dir: PathBuf,
}

impl ThemeStore {
    /// Opens the store, sweeping staging folders left by a crashed import.
    pub fn new(data_dir: &Path) -> Self {
        let store = Self {
            data_dir: data_dir.to_path_buf(),
        };
        store.sweep_staging();
        store
    }

    fn sweep_staging(&self) {
        let Ok(entries) = std::fs::read_dir(&self.data_dir) else {
            return;
        };
        for e in entries.flatten() {
            let stale = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|age| age > STALE_STAGING);
            let ours = e
                .file_name()
                .to_str()
                .is_some_and(|n| n.starts_with(STAGING_PREFIX));
            if ours && stale && e.file_type().is_ok_and(|t| t.is_dir()) {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
    }

    /// The folder a user theme lives (or would live) in. Every access to
    /// `themes/` goes through here: neither `themes/` nor the theme folder may
    /// be a symlink (`symlink_metadata`, so the link is never followed), or a
    /// theme could read or write outside the data folder.
    fn user_dir_checked(&self, name: &str) -> Result<PathBuf, StoreError> {
        let root = self.data_dir.join("themes");
        let dir = root.join(name);
        for (p, what) in [
            (&root, "themes".to_string()),
            (&dir, format!("themes/{name}")),
        ] {
            if std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(StoreError::Rejected(format!(
                    "{what} is a symbolic link, which themes may not use"
                )));
            }
        }
        Ok(dir)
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
        let themes_root = self.data_dir.join("themes");
        let root_is_link =
            std::fs::symlink_metadata(&themes_root).is_ok_and(|m| m.file_type().is_symlink());
        let mut users: Vec<String> = std::fs::read_dir(&themes_root)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|_| !root_is_link)
            // A symlinked folder is listed (as broken) rather than hidden.
            .filter(|e| e.file_type().is_ok_and(|t| t.is_symlink()) || e.path().is_dir())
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
        if RESERVED_NAMES.contains(&name) {
            bail!("{name} is a reserved name; rename the folder");
        }
        let dir = self.user_dir_checked(name).map_err(|e| anyhow!("{e}"))?;
        let src = read_theme_toml(&dir, name)?;
        let mut t = parse_theme(name, &src).map_err(join_diags)?;
        if let Some(p) = missing_font(&t, |p| contained_file(&dir, p).is_some()) {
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

    /// The name worked out from the active theme: its display name when
    /// it is a user's theme (a brand), "Training" under a built-in one (a
    /// skin). The local app's name in the header and on certificates. On
    /// the server it is only the first value of the admin's `app_name`
    /// setting (Phase 15, [`super::access`]), stored once on upgrade so
    /// nothing changes visibly; after that the setting is the name.
    pub fn app_name(&self) -> String {
        Self::app_name_of(&self.active())
    }

    /// [`ThemeStore::app_name`] for a theme already loaded as the active one.
    pub fn app_name_of(t: &Theme) -> String {
        let name = t.display_name.trim();
        if Self::is_builtin(&t.name) || name.is_empty() {
            "Training".to_string()
        } else {
            name.to_string()
        }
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
        // Resolves every component: a symlinked `fonts/` must not escape the theme.
        contained_file(&self.user_dir_checked(name).ok()?, rel)
    }
}

/// A user theme's `theme.toml`: a regular file of at most 64 KB. A link is
/// refused (never followed), so it can't show another file's text.
fn read_theme_toml(dir: &Path, name: &str) -> anyhow::Result<String> {
    let path = dir.join("theme.toml");
    let meta = std::fs::symlink_metadata(&path).map_err(|_| anyhow!("no theme called {name}"))?;
    if meta.file_type().is_symlink() {
        bail!("themes/{name}/theme.toml is a symbolic link; it must be a real file");
    }
    if !meta.is_file() {
        bail!("no theme called {name}");
    }
    if meta.len() as usize > MAX_THEME_BYTES {
        bail!("themes/{name}/theme.toml is larger than 64 KB");
    }
    std::fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))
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
const MAX_FONTS: usize = 6;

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
    match ImageKind::sniff(bytes) {
        Some(k @ ImageKind::Png) => Ok(("logo.png", k.mime())),
        Some(k @ ImageKind::Webp) => Ok(("logo.webp", k.mime())),
        _ => Err(StoreError::Rejected(
            "logos must be PNG or WebP images".into(),
        )),
    }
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
    super::base64::decode(data)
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
        if RESERVED_NAMES.contains(&name) {
            return Err(StoreError::Rejected(format!(
                "{name} is reserved; choose another theme name"
            )));
        }
        if Self::is_builtin(name) {
            return Err(StoreError::Builtin(name.to_string()));
        }
        Ok(())
    }

    /// Builds a new theme folder beside the store with `build`, then moves it
    /// into place whole: a failure leaves neither a theme nor a staging folder.
    fn create_staged(
        &self,
        name: &str,
        build: impl FnOnce(&Path) -> std::io::Result<()>,
    ) -> Result<(), StoreError> {
        let target = self.user_dir_checked(name)?;
        if target.exists() {
            return Err(StoreError::Exists(name.to_string()));
        }
        std::fs::create_dir_all(self.data_dir.join("themes"))?;
        let staging = self
            .data_dir
            .join(format!("{STAGING_PREFIX}{}", uuid::Uuid::new_v4()));
        let built = std::fs::create_dir(&staging)
            .and_then(|()| build(&staging))
            .and_then(|()| std::fs::rename(&staging, &target));
        if let Err(e) = built {
            let _ = std::fs::remove_dir_all(&staging);
            if target.join("theme.toml").exists() {
                return Err(StoreError::Exists(name.to_string()));
            }
            return Err(e.into());
        }
        Ok(())
    }

    /// The folder of an existing user theme.
    fn existing_user_dir(&self, name: &str) -> Result<PathBuf, StoreError> {
        Self::writable_name(name)?;
        let dir = self.user_dir_checked(name)?;
        if !is_regular(&dir.join("theme.toml")) {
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
        let dir = self.user_dir_checked(name).map_err(|e| anyhow!("{e}"))?;
        read_theme_toml(&dir, name)
    }

    /// Validates `src` as theme `name` without saving: the TOML rules, plus
    /// every `fonts/<file>` it names must already be uploaded.
    pub fn check(&self, name: &str, src: &str) -> Result<Theme, Vec<String>> {
        let t = parse_theme(name, src)
            .map_err(|d| d.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        let dir = self
            .user_dir_checked(name)
            .map_err(|e| vec![e.to_string()])?;
        match missing_font(&t, |p| contained_file(&dir, p).is_some()) {
            Some(p) => Err(vec![format!(
                "themes/{name}/theme.toml: {p} has not been uploaded"
            )]),
            None => Ok(t),
        }
    }

    /// Creates or replaces a user theme's theme.toml.
    pub fn save(&self, name: &str, src: &str) -> Result<Theme, StoreError> {
        Self::writable_name(name)?;
        let dir = self.user_dir_checked(name)?;
        self.check(name, src).map_err(StoreError::Invalid)?;
        // An existing folder (even one missing its theme.toml) is written in
        // place; a new theme is staged, so a failure leaves no empty folder.
        if dir.is_dir() {
            write_atomic(&dir.join("theme.toml"), src.as_bytes())?;
        } else {
            self.create_staged(name, |d| std::fs::write(d.join("theme.toml"), src))?;
        }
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
        let fonts = fonts_dir(&dir)?;
        let others = font_files(&fonts).into_iter().filter(|f| f != file).count();
        if others >= MAX_FONTS {
            return Err(StoreError::Rejected(format!(
                "a theme holds at most {MAX_FONTS} fonts"
            )));
        }
        write_atomic(&fonts.join(file), bytes)?;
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
                    data: super::base64::encode(&bytes),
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
                let data = super::base64::encode(&read(rel)?);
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
        if self.user_dir_checked(name)?.exists() {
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
        if doc.fonts.len() > MAX_FONTS {
            return Err(StoreError::Rejected(format!(
                "a theme carries at most {MAX_FONTS} fonts"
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

        self.create_staged(name, |staging| {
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
            Ok(())
        })?;
        self.get(name)
            .map_err(|e| StoreError::Invalid(vec![e.to_string()]))
    }

    /// Copies a built-in or user theme, with its logo and every uploaded
    /// font, to `new_name`, named "<old> copy". It goes through [`import`]
    /// (Self::import), so it is checked and staged exactly as an import is.
    pub fn duplicate(&self, name: &str, new_name: &str) -> Result<Theme, StoreError> {
        let mut doc = self.export(name)?;
        let old = self
            .get(name)
            .map_err(|e| StoreError::Invalid(vec![e.to_string()]))?;
        if !Self::is_builtin(name) {
            let fonts = self.user_dir_checked(name)?.join("fonts");
            doc.fonts.clear();
            for file in font_files(&fonts) {
                let rel = format!("fonts/{file}");
                if let Some(p) = self.asset_path(name, &rel) {
                    let data = super::base64::encode(&std::fs::read(p)?);
                    doc.fonts.push(ExportFont { file, data });
                }
            }
        }
        let short: String = old.display_name.chars().take(55).collect();
        doc.toml = with_display_name(&doc.toml, &format!("{short} copy"));
        doc.name = new_name.to_string();
        self.import(&doc)
    }
}

/// The valid font file names in a `fonts/` folder, sorted.
fn font_files(fonts: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(fonts)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| valid_font_file(n))
        .collect();
    v.sort();
    v
}

/// `src` with its top-level `name = ...` line replaced.
fn with_display_name(src: &str, display: &str) -> String {
    let value = toml::Value::String(display.to_string());
    let Some(line) = key_line(src, "", "name") else {
        return format!("name = {value}\n{src}");
    };
    src.lines()
        .enumerate()
        .map(|(i, l)| {
            if i + 1 == line {
                format!("name = {value}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + if src.ends_with('\n') { "\n" } else { "" }
}
