use std::fmt;
use std::path::PathBuf;

/// A problem found in a file, optionally pinned to a 1-based line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: PathBuf,
    pub line: Option<usize>,
    pub message: String,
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
