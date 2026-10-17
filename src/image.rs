//! Images served to the browser: lesson images from a module's `assets/`
//! folder and theme logos. Both are recognised by their magic bytes, never
//! by name alone, and both are looked up with a canonicalise-and-contain
//! check so a `..` or a symlink can't reach outside their folder. SVG is
//! never accepted: it can carry script.

use std::path::{Path, PathBuf};

use pulldown_cmark::{Event, Tag, TagEnd};

/// The folder at a module's root that holds its lesson images.
pub const ASSETS_DIR: &str = "assets";
/// The largest lesson image, in bytes (1 MB).
pub const MAX_LESSON_IMAGE_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    Png,
    Webp,
    Jpeg,
}

impl ImageKind {
    /// The kind of image `bytes` hold, from their magic bytes.
    pub fn sniff(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
            Some(Self::Png)
        } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            Some(Self::Webp)
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else {
            None
        }
    }

    /// The kind a lesson image's file name promises, from its extension.
    pub fn from_file_name(name: &str) -> Option<Self> {
        let (_, ext) = name.rsplit_once('.')?;
        match ext.to_ascii_lowercase().as_str() {
            "png" => Some(Self::Png),
            "webp" => Some(Self::Webp),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Jpeg => "image/jpeg",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Webp => "WebP",
            Self::Jpeg => "JPEG",
        }
    }
}

/// A regular file, not a symlink: assets must live inside their folder.
pub fn is_regular(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file())
}

/// `dir/rel` if it is a regular file whose real path stays inside `dir`.
/// Every component is resolved, so a symlinked subfolder can't escape.
/// `dir` itself must be a real folder, not a symlink, like the file.
pub fn contained_file(dir: &Path, rel: &str) -> Option<PathBuf> {
    if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return None;
    }
    let dir = dir.canonicalize().ok()?;
    let p = dir.join(rel);
    if !is_regular(&p) {
        return None;
    }
    let real = p.canonicalize().ok()?;
    real.starts_with(&dir).then_some(real)
}

/// An asset file name: one path segment of letters, digits, `.`, `-` and
/// `_`, not starting with `.`.
pub fn valid_asset_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Where a lesson image's Markdown destination points.
#[derive(Debug, PartialEq, Eq)]
pub enum ImageRef<'a> {
    /// `assets/<name>` with a well-formed name (any extension).
    Asset(&'a str),
    /// A URL with a scheme (`https:`, `data:` …) or a `//host` reference.
    Remote,
    /// Any other path: not directly inside the module's `assets/`.
    Outside,
    /// `assets/<name>` whose name has characters outside the allowed set.
    BadName(&'a str),
}

pub fn image_ref(dest: &str) -> ImageRef<'_> {
    let scheme = dest
        .split_once(':')
        .is_some_and(|(s, _)| !s.is_empty() && !s.contains('/'));
    if scheme || dest.starts_with("//") {
        return ImageRef::Remote;
    }
    match dest.strip_prefix("assets/") {
        Some(name) if name.contains('/') || name.contains('\\') => ImageRef::Outside,
        Some(name) if valid_asset_name(name) => ImageRef::Asset(name),
        Some(name) => ImageRef::BadName(name),
        None => ImageRef::Outside,
    }
}

/// An image's alt text, and whether another image was nested inside it.
pub struct Alt {
    pub text: String,
    pub nested: bool,
}

/// The alt text of an image whose `Start(Image)` was just read: the plain
/// text of every event up to its matching `End(Image)`, which is consumed.
pub fn alt_text<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Alt {
    let mut alt = Alt {
        text: String::new(),
        nested: false,
    };
    let mut depth = 1;
    for e in events.by_ref() {
        match e {
            Event::Start(Tag::Image { .. }) => {
                alt.nested = true;
                depth += 1
            }
            Event::End(TagEnd::Image) => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            Event::Text(t) | Event::Code(t) | Event::Html(t) | Event::InlineHtml(t) => {
                alt.text.push_str(&t)
            }
            Event::SoftBreak | Event::HardBreak => alt.text.push(' '),
            _ => {}
        }
    }
    alt
}

/// Why a lesson's image file can't be used.
#[derive(Debug, PartialEq, Eq)]
pub enum AssetProblem {
    Missing,
    /// The extension or the bytes are not PNG, WebP or JPEG; the message says which.
    Disallowed(String),
    TooLarge,
    /// The file exists, but its real name differs in case (this is its real
    /// name). Case-insensitive disks hide this; Linux doesn't.
    WrongCase(String),
}

/// The lesson image `name` in `module_root/assets/`: its real path and kind.
/// The extension must name an allowed kind and the bytes must match it.
pub fn lesson_image(module_root: &Path, name: &str) -> Result<(PathBuf, ImageKind), AssetProblem> {
    if !valid_asset_name(name) {
        return Err(AssetProblem::Missing);
    }
    let Some(want) = ImageKind::from_file_name(name) else {
        return Err(AssetProblem::Disallowed(format!(
            "assets/{name} isn't allowed: lesson images must be PNG, WebP or JPEG files (.png, .webp, .jpg or .jpeg)"
        )));
    };
    let assets = module_root.join(ASSETS_DIR);
    if let Some(real) = differently_cased(&assets, name) {
        return Err(AssetProblem::WrongCase(real));
    }
    let path = contained_file(&assets, name).ok_or(AssetProblem::Missing)?;
    let len = std::fs::metadata(&path)
        .map_err(|_| AssetProblem::Missing)?
        .len();
    if len > MAX_LESSON_IMAGE_BYTES {
        return Err(AssetProblem::TooLarge);
    }
    let bytes = read_head(&path).map_err(|_| AssetProblem::Missing)?;
    match ImageKind::sniff(&bytes) {
        Some(got) if got == want => Ok((path, got)),
        Some(got) => Err(AssetProblem::Disallowed(format!(
            "assets/{name} isn't a {} image, it's a {} — rename it to match",
            want.label(),
            got.label()
        ))),
        None => Err(AssetProblem::Disallowed(format!(
            "assets/{name} isn't a {} image — lesson images must be PNG, WebP or JPEG",
            want.label()
        ))),
    }
}

/// The real name of the entry in `dir` that matches `name` only when case
/// is ignored, or `None` when `name` itself is there (or nothing like it is).
fn differently_cased(dir: &Path, name: &str) -> Option<String> {
    let names: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    if names.iter().any(|n| n == name) {
        return None;
    }
    names.into_iter().find(|n| n.eq_ignore_ascii_case(name))
}

/// The first bytes of a file: enough for [`ImageKind::sniff`].
fn read_head(p: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let mut head = Vec::with_capacity(12);
    std::fs::File::open(p)?.take(12).read_to_end(&mut head)?;
    Ok(head)
}

/// Text for HTML attribute values and element content.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_magic_bytes() {
        assert_eq!(ImageKind::sniff(b"\x89PNG\r\n\x1a\n"), Some(ImageKind::Png));
        assert_eq!(ImageKind::sniff(b"RIFF\0\0\0\0WEBP"), Some(ImageKind::Webp));
        assert_eq!(ImageKind::sniff(b"\xff\xd8\xff\xe0"), Some(ImageKind::Jpeg));
        assert_eq!(ImageKind::sniff(b"<svg/>"), None);
        assert_eq!(ImageKind::sniff(b"\xff\xd8"), None);
    }

    #[test]
    fn classifies_destinations() {
        assert_eq!(image_ref("assets/a.png"), ImageRef::Asset("a.png"));
        assert_eq!(image_ref("assets/a.svg"), ImageRef::Asset("a.svg"));
        assert_eq!(image_ref("https://x/a.png"), ImageRef::Remote);
        assert_eq!(image_ref("//x/a.png"), ImageRef::Remote);
        assert_eq!(image_ref("data:image/png;base64,AA"), ImageRef::Remote);
        assert_eq!(image_ref("assets/sub/a.png"), ImageRef::Outside);
        assert_eq!(image_ref("assets/..\\a.png"), ImageRef::Outside);
        assert_eq!(image_ref("./assets/a.png"), ImageRef::Outside);
        assert_eq!(image_ref("a.png"), ImageRef::Outside);
        assert_eq!(image_ref("assets/.."), ImageRef::BadName(".."));
        assert_eq!(
            image_ref("assets/my%20dog.png"),
            ImageRef::BadName("my%20dog.png")
        );
    }

    #[test]
    fn escapes_attribute_text() {
        assert_eq!(escape_html("a\"<b>&'"), "a&quot;&lt;b&gt;&amp;&#39;");
    }
}
