//! Reading `wsl.exe --list` output to pick the distribution a terminal
//! lesson runs. Pure, so it is tested on every OS; only Windows runs
//! `wsl.exe` (see `windows::wsl_distro`).

/// `wsl.exe` writes UTF-16LE (usually with a byte-order mark); with
/// `WSL_UTF8=1` set it writes UTF-8 instead, told apart by the NUL high
/// bytes UTF-16 gives ASCII text. Marks and NULs are dropped either way.
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn decode(bytes: &[u8]) -> String {
    let utf16 = bytes.starts_with(&[0xff, 0xfe]) || bytes.get(1) == Some(&0);
    let text = if utf16 {
        utf16le(bytes)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    text.chars()
        .filter(|&c| c != '\u{feff}' && c != '\0')
        .collect()
}

/// `bytes` read as UTF-16LE, a byte-order mark dropped, an odd last byte
/// ignored, anything malformed replaced.
fn utf16le(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let text = String::from_utf16_lossy(&units);
    text.strip_prefix('\u{feff}')
        .map(str::to_string)
        .unwrap_or(text)
}

/// How many character pairs, at the least, make a leading run without a
/// byte-order mark count as UTF-16LE (fewer only when the run is the
/// whole output).
const UTF16_SAMPLE: usize = 8;

/// Whether `p` is one UTF-16LE unit of the kind `wsl.exe`'s messages are
/// made of: a non-NUL low byte with a NUL high byte (ASCII and Latin-1).
fn plain_unit(p: &[u8]) -> bool {
    p[0] != 0 && p[1] == 0
}

/// How many leading bytes of `bytes` are UTF-16LE text (0 for none): a
/// byte-order mark, then units, or, without a mark, at least
/// [`UTF16_SAMPLE`] units (or all of a shorter output). The run is units of
/// [`plain_unit`]'s kind, plus any other unit with one of those right after
/// it (a dash or a letter past Latin-1 inside a sentence); it ends where
/// that pattern breaks.
fn utf16_run(bytes: &[u8]) -> usize {
    let bom = bytes.starts_with(&[0xff, 0xfe]);
    let body = if bom { &bytes[2..] } else { bytes };
    let units: Vec<&[u8]> = body.chunks_exact(2).collect();
    let mut n = 0;
    while n < units.len() {
        let next_plain = units.get(n + 1).is_some_and(|u| plain_unit(u));
        if plain_unit(units[n]) || (units[n] != [0, 0] && next_plain) {
            n += 1;
        } else {
            break;
        }
    }
    let whole = n == units.len() && body.len().is_multiple_of(2) && n > 0;
    match (bom, n >= UTF16_SAMPLE || whole) {
        (true, _) => 2 + 2 * n,
        (false, true) => 2 * n,
        (false, false) => 0,
    }
}

/// A program's pipe output as text. `wsl.exe`'s own messages (a warning
/// or an error starting the distribution, `--status`, `--version`) are
/// UTF-16LE unless `WSL_UTF8=1` is honoured, while a Linux program it runs
/// writes its own bytes, usually UTF-8; one stream can hold both, a
/// warning first. So for output `from_wsl`, a leading run that is UTF-16LE
/// ([`utf16_run`]) is decoded as such, the rest as UTF-8, and stray NULs
/// and byte-order marks are dropped, as [`decode`] does. Every other
/// program's output is lossy UTF-8 as before. Pure, so tested on every OS.
pub(super) fn output_text(from_wsl: bool, bytes: &[u8]) -> String {
    if !from_wsl {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let (head, rest) = bytes.split_at(utf16_run(bytes));
    let text = utf16le(head) + &String::from_utf8_lossy(rest);
    text.chars()
        .filter(|&c| c != '\u{feff}' && c != '\0')
        .collect()
}

/// Whether `name` is a distribution a learner can work in: Docker
/// Desktop's own (`docker-desktop`, `docker-desktop-data`) are not, nor is a
/// line with whitespace (a sentence such as "Windows Subsystem for Linux has
/// no installed distributions", as no distribution's name holds a space).
fn usable(name: &str) -> bool {
    !name.is_empty() && !name.starts_with("docker-desktop") && !name.contains(char::is_whitespace)
}

/// An absolute Windows path (`C:\Users\a`, `C:/Users/a`) as WSL sees it
/// (`/mnt/c/Users/a`): drive letter lower-cased, backslashes to slashes.
/// A `\\?\` verbatim prefix is dropped first. Any other path comes back
/// unchanged, UNC paths (`\\?\UNC\...` too) and relative ones included. Pure, so tested on every OS.
pub fn to_wsl_path(p: &std::path::Path) -> String {
    let s = p.to_string_lossy();
    match drive_rest(&s) {
        Some((drive, rest)) => {
            let rest = rest.replace('\\', "/");
            format!("/mnt/{}{}", drive.to_ascii_lowercase(), rest)
        }
        None => s.into_owned(),
    }
}

/// `("C", "\\Users\\a")` for `C:\Users\a` or `C:/Users/a`; `None` unless a
/// drive letter, a colon and a separator (or the end) start `s`.
fn drive_rest(s: &str) -> Option<(char, &str)> {
    // `\\?\C:\x` is the same file; `\\?\UNC\...` has no drive and falls out below.
    let s = s.strip_prefix(r"\\?\").unwrap_or(s);
    let mut chars = s.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    if chars.next()? != ':' {
        return None;
    }
    let rest = &s[2..];
    (rest.is_empty() || rest.starts_with(['\\', '/'])).then_some((drive, rest))
}

/// What a Windows command check runs instead of `argv`: `python3` becomes
/// `py -3` when `has_py` (the launcher is on PATH), else `python`; `sh`
/// becomes `wsl.exe -d <distro> --exec sh` with each absolute Windows path
/// argument translated, and is left alone when there is no `distro` (the
/// spawn then fails with the usual not-installed message). Anything else is
/// unchanged. `--exec` makes `wsl.exe` start `sh` itself with the arguments
/// as Windows split them, instead of handing one command line to the
/// distribution's default shell, which would split and expand it again
/// (`$0`, quotes). The interactive course shell has no command, so it
/// doesn't use this ([`interactive_args`]). Pure, so tested on every OS.
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn map_for_windows(argv: &[String], has_py: bool, distro: Option<&str>) -> Vec<String> {
    let rest = || argv[1..].iter().cloned();
    match argv.first().map(String::as_str) {
        Some("python3") if has_py => ["py", "-3"]
            .map(String::from)
            .into_iter()
            .chain(rest())
            .collect(),
        Some("python3") => std::iter::once("python".to_string())
            .chain(rest())
            .collect(),
        Some("sh") => match distro {
            Some(name) => ["wsl.exe", "-d", name, "--exec", "sh"]
                .map(String::from)
                .into_iter()
                .chain(rest().map(|a| match drive_rest(&a) {
                    Some(_) => to_wsl_path(std::path::Path::new(&a)),
                    None => a,
                }))
                .collect(),
            None => argv.to_vec(),
        },
        _ => argv.to_vec(),
    }
}

/// `wsl.exe`'s arguments for a terminal lesson's interactive shell in
/// `distro`: the distribution's own login shell, so no command and no
/// `--exec`.
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn interactive_args(distro: &str) -> [&str; 2] {
    ["-d", distro]
}

/// The usable names in `wsl.exe --list --quiet` output (one per line).
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn usable_distros(quiet: &str) -> Vec<String> {
    quiet
        .lines()
        .map(str::trim)
        .filter(|n| usable(n))
        .map(str::to_string)
        .collect()
}

/// The default distribution in `wsl.exe --list --verbose` output: the
/// line marked `*` (`* Ubuntu  Running  2`); names hold no spaces.
fn default_distro(verbose: &str) -> Option<String> {
    verbose.lines().find_map(|line| {
        let rest = line.trim().strip_prefix('*')?;
        rest.split_whitespace().next().map(str::to_string)
    })
}

/// The distribution to run: the default if it is usable, else the first
/// usable one; `None` when there is none (WSL without a distribution, or
/// with Docker Desktop's alone).
#[cfg_attr(not(windows), allow(dead_code))]
pub(super) fn pick(usable_names: &[String], verbose: Option<&str>) -> Option<String> {
    let default = verbose.and_then(default_distro);
    default
        .filter(|d| usable_names.contains(d))
        .or_else(|| usable_names.first().cloned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `s` as `wsl.exe` writes it: UTF-16LE with a byte-order mark.
    fn utf16(s: &str) -> Vec<u8> {
        let mut out = vec![0xff, 0xfe];
        for u in s.encode_utf16() {
            out.extend_from_slice(&u.to_le_bytes());
        }
        out
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn utf16_with_bom_decodes_and_lists_names() {
        let out = decode(&utf16("Ubuntu\r\nDebian\r\n"));
        assert_eq!(usable_distros(&out), names(&["Ubuntu", "Debian"]));
    }

    #[test]
    fn utf16_without_bom_and_utf8_both_decode() {
        let mut no_bom = utf16("Ubuntu\r\n");
        no_bom.drain(..2);
        assert_eq!(usable_distros(&decode(&no_bom)), names(&["Ubuntu"]));
        assert_eq!(usable_distros(&decode(b"Ubuntu\n")), names(&["Ubuntu"]));
    }

    /// `s` as UTF-16LE with no byte-order mark, as `wsl.exe --status` pipes it.
    fn utf16_bare(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(|u| u.to_le_bytes()).collect()
    }

    #[test]
    fn wsl_output_in_utf16le_reads_as_text() {
        let status = "Default Distribution: Ubuntu\r\nDefault Version: 2\r\n";
        assert_eq!(output_text(true, &utf16_bare(status)), status);
        // With the mark too (dropped), and a message past ASCII.
        let err = "Fehler: Die Verteilung wurde nicht gefunden. – Wsl/Service\r\n";
        assert_eq!(output_text(true, &utf16(err)), err);
        // The raw sample bytes, spelled out.
        let bytes = [0x57, 0, 0x53, 0, 0x4c, 0, 0x20, 0, 0x32, 0, 0x0a, 0];
        assert_eq!(output_text(true, &bytes), "WSL 2\n");
    }

    #[test]
    fn a_linux_program_through_wsl_stays_utf8() {
        let out = "Linux 5.15.167.4-microsoft-standard-WSL2\n";
        assert_eq!(output_text(true, out.as_bytes()), out);
        assert_eq!(output_text(true, "é ü\n".as_bytes()), "é ü\n");
        assert_eq!(output_text(true, b""), "");
        assert_eq!(output_text(true, b"x"), "x");
        // A NUL in the middle of UTF-8 text isn't taken for UTF-16; the
        // stray NUL is dropped.
        assert_eq!(output_text(true, b"ab\0c"), "abc");
    }

    #[test]
    fn a_utf16_warning_then_utf8_output_reads_as_both() {
        let warning = "wsl: A localhost proxy configuration was detected.\r\n";
        let mut bytes = utf16(warning);
        bytes.extend_from_slice("Linux 6.6.87.2-microsoft-standard-WSL2\né\n".as_bytes());
        assert_eq!(
            output_text(true, &bytes),
            format!("{warning}Linux 6.6.87.2-microsoft-standard-WSL2\né\n")
        );
        // Without the mark too, once the run is long enough.
        let mut bytes = utf16_bare(warning);
        bytes.extend_from_slice(b"Darwin 24.1.0\n");
        assert_eq!(
            output_text(true, &bytes),
            format!("{warning}Darwin 24.1.0\n")
        );
        // A short run that isn't the whole output is UTF-8 with NULs.
        assert_eq!(output_text(true, b"a\0b\0cd"), "abcd");
    }

    #[test]
    fn other_programs_are_never_read_as_utf16() {
        let bytes = utf16_bare("hi\n");
        assert_eq!(output_text(false, &bytes), "h\0i\0\n\0");
    }

    #[test]
    fn nuls_are_dropped() {
        assert_eq!(decode(&utf16("Ub\0untu")), "Ubuntu");
    }

    #[test]
    fn docker_only_is_not_usable() {
        let out = decode(&utf16("docker-desktop\r\ndocker-desktop-data\r\n"));
        let found = usable_distros(&out);
        assert!(found.is_empty(), "{found:?}");
        assert_eq!(pick(&found, None), None);
    }

    fn v(a: &[&str]) -> Vec<String> {
        names(a)
    }

    #[test]
    fn verbatim_drive_paths_translate_and_unc_does_not() {
        let t = |s: &str| to_wsl_path(std::path::Path::new(s));
        assert_eq!(t(r"\\?\C:\Users\a"), "/mnt/c/Users/a");
        assert_eq!(t(r"\\?\UNC\srv\share\x"), r"\\?\UNC\srv\share\x");
    }

    #[test]
    fn python3_maps_to_the_launcher_or_python() {
        let argv = v(&["python3", "c.py", "x"]);
        assert_eq!(
            map_for_windows(&argv, true, None),
            v(&["py", "-3", "c.py", "x"])
        );
        assert_eq!(
            map_for_windows(&argv, false, Some("U")),
            v(&["python", "c.py", "x"])
        );
        assert_eq!(
            map_for_windows(&v(&["python3"]), true, None),
            v(&["py", "-3"])
        );
    }

    #[test]
    fn sh_runs_in_the_picked_distribution() {
        let argv = v(&["sh", r"C:\w\check.sh", "-c", "/mnt/x", "$LESSON_DIR"]);
        assert_eq!(
            map_for_windows(&argv, true, Some("Debian")),
            v(&[
                "wsl.exe",
                "-d",
                "Debian",
                "--exec",
                "sh",
                "/mnt/c/w/check.sh",
                "-c",
                "/mnt/x",
                "$LESSON_DIR"
            ])
        );
        assert_eq!(map_for_windows(&argv, true, None), argv);
    }

    #[test]
    fn a_command_runs_through_exec_not_the_default_shell() {
        let argv = v(&["sh", "-c", "uname -sr"]);
        assert_eq!(
            map_for_windows(&argv, true, Some("Ubuntu")),
            v(&["wsl.exe", "-d", "Ubuntu", "--exec", "sh", "-c", "uname -sr"])
        );
    }

    #[test]
    fn the_interactive_shell_has_no_exec() {
        assert_eq!(interactive_args("Ubuntu"), ["-d", "Ubuntu"]);
    }

    #[test]
    fn other_programs_and_empty_argv_are_unchanged() {
        let argv = v(&["nvim", "--clean"]);
        assert_eq!(map_for_windows(&argv, true, Some("U")), argv);
        assert!(map_for_windows(&[], true, Some("U")).is_empty());
    }

    #[test]
    fn a_sentence_is_not_a_distribution() {
        let out = "Windows Subsystem for Linux has no installed distributions.\r\nUbuntu\r\n";
        assert_eq!(usable_distros(out), names(&["Ubuntu"]));
    }

    #[test]
    fn empty_output_is_not_usable() {
        assert!(usable_distros(&decode(&[])).is_empty());
        assert!(usable_distros(&decode(&utf16("\r\n\r\n"))).is_empty());
    }

    #[test]
    fn the_marked_default_is_preferred() {
        let usable_names = names(&["Debian", "Ubuntu"]);
        let verbose = decode(&utf16(
            "  NAME      STATE     VERSION\r\n  Debian    Stopped   2\r\n* Ubuntu    Running   2\r\n",
        ));
        assert_eq!(
            pick(&usable_names, Some(&verbose)).as_deref(),
            Some("Ubuntu")
        );
    }

    #[test]
    fn an_unusable_default_falls_back_to_the_first_usable() {
        let usable_names = names(&["Ubuntu"]);
        let verbose =
            "  NAME  STATE  VERSION\n* docker-desktop  Running  2\n  Ubuntu  Stopped  2\n";
        assert_eq!(
            pick(&usable_names, Some(verbose)).as_deref(),
            Some("Ubuntu")
        );
        assert_eq!(pick(&usable_names, None).as_deref(), Some("Ubuntu"));
    }
}
