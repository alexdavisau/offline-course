//! The `tool` check (design section 3.4): a program's version, read from
//! what `command` prints. The same expression reads output the learner
//! pasted (any role) and output of the local app's direct run.

use super::{CheckOutcome, CheckSpec};
use regex::Regex;

/// How long the local app's direct run of a tool's command may take.
pub const TOOL_TIMEOUT_SECS: u64 = 10;

/// How much of a direct run's output is checked, saved and shown: a
/// version is printed near the top, so 64 KiB is plenty.
pub const TOOL_OUTPUT_CAP: usize = 64 * 1024;

/// What ends a direct run's output that was cut short.
pub const OUTPUT_CUT_NOTE: &str = "\n[the output was longer than 64 KiB, so it was cut here]";

/// A direct run's output at most [`TOOL_OUTPUT_CAP`] bytes (cut at a
/// character boundary), ending with [`OUTPUT_CUT_NOTE`] when anything was
/// left off: by this cap, or already (`cut`, the run's own 1 MiB caps).
pub fn cap_output(mut text: String, cut: bool) -> String {
    let over = text.len() > TOOL_OUTPUT_CAP;
    if over {
        let mut end = TOOL_OUTPUT_CAP;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    if over || cut {
        text.push_str(OUTPUT_CUT_NOTE);
    }
    text
}

/// How the output reached the check: pasted by the learner, or from the
/// local app's direct run, where the page shows no paste box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolMode {
    Pasted,
    Direct,
}

/// What the learner types for this tool on OS family `os` (`windows`,
/// `macos` or `linux`; a `linux-*` practice OS counts as `linux`): the
/// lesson's `display` for it where there is one, otherwise `command` as
/// written ([`command_text`]). The page shows the same (`toolCommandText`
/// in `web/practice_os.js`). `None` for any spec other than `tool`.
pub fn shown_command(spec: &CheckSpec, os: Option<&str>) -> Option<String> {
    let CheckSpec::Tool {
        command, display, ..
    } = spec
    else {
        return None;
    };
    let family = os.map(|o| if o.starts_with("linux") { "linux" } else { o });
    let shown = family
        .and_then(|f| display.get(f))
        .filter(|d| !d.trim().is_empty())
        .cloned();
    Some(shown.unwrap_or_else(|| command_text(command)))
}

/// A direct run that didn't finish within [`TOOL_TIMEOUT_SECS`].
pub fn direct_timeout_message(shown: &str) -> String {
    format!("{shown} didn't finish within {TOOL_TIMEOUT_SECS} s: run it in a terminal to see what it prints")
}

/// A direct run whose output couldn't be read in full.
pub fn direct_unreadable_message(shown: &str) -> String {
    format!(
        "what {shown} printed couldn't be read in full: run it in a terminal to see what it prints"
    )
}

/// [`check_tool_output_as`] for pasted output, naming `command` as written.
pub fn check_tool_output(spec: &CheckSpec, text: &str) -> CheckOutcome {
    check_tool_output_as(spec, text, None, ToolMode::Pasted)
}

/// Reads the version from `text` and compares it with the minimum. `\r` is
/// dropped first (Windows output pasted as is); the first match of
/// `version` decides. Versions compare as dotted numbers, part by part,
/// with missing parts counting as 0 (`0.10` is `0.10.0`, later than `0.9.5`).
/// With no version, the message names what the learner types on `os`
/// ([`shown_command`]) and, in pasted mode only, asks for a paste.
/// Any spec other than `tool` fails: it has no version to read.
pub fn check_tool_output_as(
    spec: &CheckSpec,
    text: &str,
    os: Option<&str>,
    mode: ToolMode,
) -> CheckOutcome {
    let CheckSpec::Tool {
        name,
        version,
        min_version,
        ..
    } = spec
    else {
        return fail("this lesson's check isn't a tool check".to_string());
    };
    let Ok(re) = Regex::new(version) else {
        return fail("this lesson's version expression doesn't compile".to_string());
    };
    let text = text.replace('\r', "");
    let found = re
        .captures(&text)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
        .filter(|v| parse_dotted(v).is_some());
    let Some(found) = found else {
        let shown = shown_command(spec, os).unwrap_or_default();
        return fail(match mode {
            ToolMode::Pasted => format!(
                "no version found in that output: run {shown} and paste everything it prints"
            ),
            ToolMode::Direct => format!(
                "no version found in what {shown} printed: run it in a terminal to see what it prints"
            ),
        });
    };
    match (parse_dotted(&found), parse_dotted(min_version)) {
        (Some(have), Some(need)) if at_least(&have, &need) => CheckOutcome::from_failures(vec![]),
        (Some(_), Some(_)) => fail(format!(
            "found {name} {found}; this course needs {min_version} or later"
        )),
        _ => fail("this lesson's minimum version isn't a dotted number".to_string()),
    }
}

/// `command` as the learner types it: the words joined by spaces, a word
/// holding a space or a character a shell treats specially in single
/// quotes (`sh -c 'uname -sr'`). This is POSIX quoting; PowerShell reads
/// single quotes the same way except in a word holding an apostrophe,
/// which it escapes differently. The page writes it the same way
/// (`commandText` in `web/practice_os.js`).
pub fn command_text(command: &[String]) -> String {
    let plain = |w: &str| {
        !w.is_empty()
            && w.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_%+=:./-".contains(c))
    };
    command
        .iter()
        .map(|w| {
            if plain(w) {
                w.clone()
            } else {
                format!("'{}'", w.replace('\'', "'\\''"))
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn fail(msg: String) -> CheckOutcome {
    CheckOutcome::from_failures(vec![msg])
}

/// `1.2.3` as `[1, 2, 3]`. Each part is read up to its first non-digit, so
/// `3.12.0rc1` is `[3, 12, 0]`; a part with no leading digit (or an empty
/// one) makes it no version at all.
fn parse_dotted(v: &str) -> Option<Vec<u64>> {
    v.trim()
        .split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

/// Whether `have` is `need` or later, part by part, missing parts as 0.
fn at_least(have: &[u64], need: &[u64]) -> bool {
    let n = have.len().max(need.len());
    let at = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
    for i in 0..n {
        match at(have, i).cmp(&at(need, i)) {
            std::cmp::Ordering::Greater => return true,
            std::cmp::Ordering::Less => return false,
            std::cmp::Ordering::Equal => {}
        }
    }
    true
}

/// The keys a tool check's `display` may use: the OS families the page
/// compares (`osFamily` in `web/practice_os.js`).
pub const DISPLAY_FAMILIES: [&str; 3] = ["windows", "macos", "linux"];

/// A tool check's authoring mistakes (reported by `validate`): an empty
/// field, a `version` that doesn't compile or hasn't exactly one capture
/// group, and a `min_version` that isn't dotted numbers.
pub(super) fn problems(
    name: &str,
    command: &[String],
    version: &str,
    min_version: &str,
    display: &std::collections::BTreeMap<String, String>,
) -> Vec<String> {
    let mut out = Vec::new();
    for (os, shown) in display {
        if !DISPLAY_FAMILIES.contains(&os.as_str()) {
            out.push(format!(
                "tool `display` key {os:?} isn't an OS family: use windows, macos or linux"
            ));
        } else if shown.trim().is_empty() {
            out.push(format!(
                "tool `display` for {os} is empty: write the command as the learner types it there"
            ));
        }
    }
    if name.trim().is_empty() {
        out.push(
            "a tool check needs a `name`: the program as the learner knows it, such as \"Neovim\""
                .to_string(),
        );
    }
    if command.first().is_none_or(|p| p.trim().is_empty()) {
        out.push(
            "a tool check needs a `command`: the program and its arguments, such as [\"nvim\", \"--version\"]"
                .to_string(),
        );
    }
    match Regex::new(version) {
        _ if version.trim().is_empty() => out.push(
            "a tool check needs a `version`: an expression with one capture group around the version number".to_string(),
        ),
        Err(_) => out.push(format!("tool `version` {version:?} doesn't compile as a regular expression")),
        Ok(re) if re.captures_len() != 2 => out.push(format!(
            "tool `version` must have exactly one capture group (…) around the version number; it has {}",
            re.captures_len() - 1
        )),
        Ok(_) => {}
    }
    let dotted = !min_version.is_empty()
        && min_version
            .split('.')
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    if !dotted {
        out.push(format!(
            "tool `min_version` {min_version:?} must be dotted numbers, such as \"0.10\""
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_is_capped_at_a_character_boundary() {
        assert_eq!(cap_output("short".into(), false), "short");
        assert_eq!(
            cap_output("short".into(), true),
            format!("short{OUTPUT_CUT_NOTE}")
        );
        // A two-byte character straddling the cap is left off whole.
        let text = format!("{}é", "x".repeat(TOOL_OUTPUT_CAP - 1));
        let out = cap_output(text, false);
        assert_eq!(
            out,
            format!("{}{OUTPUT_CUT_NOTE}", "x".repeat(TOOL_OUTPUT_CAP - 1))
        );
    }

    #[test]
    fn a_command_is_shown_as_typed() {
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(command_text(&w(&["nvim", "--version"])), "nvim --version");
        assert_eq!(
            command_text(&w(&["sh", "-c", "uname -sr"])),
            "sh -c 'uname -sr'"
        );
        assert_eq!(command_text(&w(&["echo", "$0"])), "echo '$0'");
        assert_eq!(command_text(&w(&["echo", "it's"])), r"echo 'it'\''s'");
        assert_eq!(command_text(&w(&["printf", ""])), "printf ''");
        // `,` and `@` are quoted: PowerShell reads them specially.
        assert_eq!(command_text(&w(&["echo", "a,b"])), "echo 'a,b'");
        assert_eq!(command_text(&w(&["echo", "@x"])), "echo '@x'");
    }

    #[test]
    fn display_keys_must_be_os_families_with_text() {
        let cmd = ["python3".to_string(), "--version".to_string()];
        let d = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<std::collections::BTreeMap<_, _>>()
        };
        let ok = d(&[("windows", "py --version"), ("linux", "python3 --version")]);
        assert!(problems("Python", &cmd, r"Python (\d+\.\d+)", "3.10", &ok).is_empty());
        let bad = d(&[("win", "py --version"), ("macos", " ")]);
        let p = problems("Python", &cmd, r"Python (\d+\.\d+)", "3.10", &bad);
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p[0].contains("macos") && p[0].contains("empty"), "{p:?}");
        assert!(p[1].contains("\"win\""), "{p:?}");
    }

    #[test]
    fn dotted_versions_compare_part_by_part() {
        let v = |s| parse_dotted(s).unwrap();
        assert!(at_least(&v("0.10"), &v("0.9.5")));
        assert!(!at_least(&v("0.9.5"), &v("0.10")));
        assert!(at_least(&v("0.10"), &v("0.10.0")));
        assert!(at_least(&v("3.12.0rc1"), &v("3.12")));
        assert!(parse_dotted("v1.2").is_none());
        assert!(parse_dotted("1..2").is_none());
    }
}
