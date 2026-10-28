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
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    };
    text.chars()
        .filter(|&c| c != '\u{feff}' && c != '\0')
        .collect()
}

/// Whether `name` is a distribution a learner can work in: Docker
/// Desktop's own (`docker-desktop`, `docker-desktop-data`) are not.
fn usable(name: &str) -> bool {
    !name.is_empty() && !name.starts_with("docker-desktop")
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
