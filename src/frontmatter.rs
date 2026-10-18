/// A lesson file split into its TOML front matter and Markdown body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontMatter {
    pub toml: String,
    /// 1-based line number of the first TOML line.
    pub toml_first_line: usize,
    pub body: String,
}

/// Split `+++`-fenced TOML front matter from the body. The error is `(line, reason)`.
pub fn split_front_matter(text: &str) -> Result<FrontMatter, (usize, String)> {
    let mut lines = text.split_inclusive('\n');
    let first = lines.next().unwrap_or("");
    if first.trim_end_matches(['\r', '\n']) != "+++" {
        return Err((1, "missing opening +++ fence on the first line".to_string()));
    }
    let mut offset = first.len();
    let toml_start = offset;
    for line in lines {
        if line.trim_end_matches(['\r', '\n']) == "+++" {
            return Ok(FrontMatter {
                toml: text[toml_start..offset].to_string(),
                toml_first_line: 2,
                body: text[offset + line.len()..].to_string(),
            });
        }
        offset += line.len();
    }
    Err((1, "front matter has no closing +++ fence".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn splits_front_matter() {
        let f = split_front_matter("+++\nwork_area = \"answer\"\n+++\n# T\n").unwrap();
        assert_eq!(f.toml.trim(), "work_area = \"answer\"");
        assert_eq!(f.toml_first_line, 2);
        assert!(f.body.starts_with("# T"));
    }
    #[test]
    fn missing_opening_fence() {
        assert_eq!(split_front_matter("# T\n").unwrap_err().0, 1);
    }
    #[test]
    fn unclosed_fence() {
        assert!(split_front_matter("+++\na=1\n")
            .unwrap_err()
            .1
            .contains("closing +++"));
    }
    #[test]
    fn crlf_accepted() {
        assert!(split_front_matter("+++\r\na=1\r\n+++\r\n# T\r\n").is_ok());
    }
}
