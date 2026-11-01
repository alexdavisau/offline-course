use std::fmt;
use std::path::PathBuf;

/// A problem found in a file, optionally pinned to a 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: PathBuf,
    pub line: Option<usize>,
    pub message: String,
}

impl Diagnostic {
    /// This diagnostic with its file named by its place in a bundle or
    /// course, `<name>/<path inside root>`, when the file is under `root`
    /// (a staging folder); unchanged otherwise. The parts are joined with
    /// `/` on every OS: the name is a package path, the same one a zip
    /// entry and the server use, never a Windows path with `\`.
    pub fn rebased(self, root: &std::path::Path, name: &str) -> Diagnostic {
        let file = match self.file.strip_prefix(root) {
            Ok(rel) => {
                let mut s = name.to_string();
                for part in rel.components() {
                    s.push('/');
                    s.push_str(&part.as_os_str().to_string_lossy());
                }
                PathBuf::from(s)
            }
            Err(_) => self.file,
        };
        Diagnostic { file, ..self }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{}: {}", self.file.display(), line, self.message),
            None => write!(f, "{}: {}", self.file.display(), self.message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebased_names_the_file_in_the_package_with_slashes() {
        let root = std::path::Path::new("staging").join("x");
        let d = Diagnostic {
            file: root.join("01-basics").join("02-word").join("lesson.md"),
            line: Some(3),
            message: "m".into(),
        };
        assert_eq!(
            d.clone().rebased(&root, "greet@1.0.0").to_string(),
            "greet@1.0.0/01-basics/02-word/lesson.md:3: m"
        );
        // A file outside the root keeps its own path.
        let other = std::path::Path::new("elsewhere");
        assert_eq!(d.clone().rebased(other, "greet@1.0.0"), d);
    }
    #[test]
    fn diag_display() {
        let d = Diagnostic {
            file: "a/lesson.md".into(),
            line: Some(6),
            message: "expected value is empty".into(),
        };
        assert_eq!(d.to_string(), "a/lesson.md:6: expected value is empty");
    }
    #[test]
    fn diag_display_without_line() {
        let d = Diagnostic {
            file: "a/lesson.md".into(),
            line: None,
            message: "bad".into(),
        };
        assert_eq!(d.to_string(), "a/lesson.md: bad");
    }
}
