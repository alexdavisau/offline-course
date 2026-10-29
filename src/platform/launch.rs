//! Turning a command check's `run` and `env` into what the OS spawns:
//! `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` expanded (no shell), the
//! program mapped for Windows, and, when it runs in WSL, the folders in WSL
//! form plus a `WSLENV` that carries them across. Pure, so it is tested on
//! every OS; only Windows supplies the facts (`py` on PATH, the distribution).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use super::wsl::{map_for_windows, to_wsl_path};

/// The variables Windows programs expect to find set (PowerShell and
/// Winsock fail without `SystemRoot`). Data on every OS so the check
/// validator can reserve them.
pub const WINDOWS_KEPT_ENV: &[&str] = &[
    "SystemRoot",
    "SystemDrive",
    "windir",
    "ComSpec",
    "PATHEXT",
    "TEMP",
    "TMP",
    "USERPROFILE",
    "USERNAME",
    "HOMEDRIVE",
    "HOMEPATH",
    "APPDATA",
    "LOCALAPPDATA",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "CommonProgramW6432",
    "ALLUSERSPROFILE",
    "PUBLIC",
    "NUMBER_OF_PROCESSORS",
    "PROCESSOR_ARCHITECTURE",
    "OS",
];

/// The three folders a check's text may name.
#[derive(Clone, Copy)]
pub struct Dirs<'a> {
    pub module: &'a Path,
    pub lesson: &'a Path,
    pub work: &'a Path,
}

/// What to spawn: the program and arguments, and the variables to set on top
/// of the framework's defaults (the check's own `env` first, then the three
/// folders, then `WSLENV` when the program runs in WSL).
#[derive(Debug, PartialEq, Eq)]
pub struct Launch {
    pub argv: Vec<OsString>,
    pub env: Vec<(String, OsString)>,
}

/// A folder as the program will see it.
fn folder(wsl: bool, p: &Path) -> OsString {
    if wsl {
        to_wsl_path(p).into()
    } else {
        p.as_os_str().to_owned()
    }
}

/// `s` with `$LESSON_DIR`, `$MODULE_DIR` and `$WORK_DIR` replaced by the
/// folders, in WSL form when `wsl`. A `$NAME` is the longest run of letters,
/// digits and underscores, so `$LESSON_DIRS` is another variable; any other
/// name, and a lone `$`, stays as written, and there is no escape for a
/// literal `$LESSON_DIR`. The result is an `OsString`, so a folder that is
/// not valid UTF-8 survives.
fn expand(s: &str, dirs: Dirs, wsl: bool) -> OsString {
    let mut out = OsString::new();
    let mut rest = s;
    while let Some(at) = rest.find('$') {
        out.push(&rest[..at]);
        let after = &rest[at + 1..];
        let len = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        match &after[..len] {
            "LESSON_DIR" => out.push(folder(wsl, dirs.lesson)),
            "MODULE_DIR" => out.push(folder(wsl, dirs.module)),
            "WORK_DIR" => out.push(folder(wsl, dirs.work)),
            _ => out.push(&rest[at..at + 1 + len]),
        }
        rest = &after[len..];
    }
    out.push(rest);
    out
}

/// `existing` (an inherited `WSLENV`) with every entry for one of `names`
/// dropped, whatever its flags, then those names added bare. Our values are
/// already in WSL form, so an inherited flag such as `/p` would translate
/// them a second time. Unrelated inherited entries keep their place and flags.
fn wslenv(existing: Option<&str>, names: &[&str]) -> String {
    let mut entries: Vec<&str> = existing
        .unwrap_or("")
        .split(':')
        .filter(|e| !e.is_empty())
        .filter(|e| !names.contains(&e.split('/').next().unwrap_or("")))
        .collect();
    entries.extend(names);
    entries.join(":")
}

fn build(
    mapped: &[String],
    wsl: bool,
    env: &BTreeMap<String, String>,
    dirs: Dirs,
    inherited_wslenv: Option<&str>,
) -> Launch {
    let argv = mapped.iter().map(|a| expand(a, dirs, wsl)).collect();
    let mut vars: Vec<(String, OsString)> = env
        .iter()
        .map(|(k, v)| (k.clone(), expand(v, dirs, wsl)))
        .collect();
    vars.push(("MODULE_DIR".into(), folder(wsl, dirs.module)));
    vars.push(("LESSON_DIR".into(), folder(wsl, dirs.lesson)));
    vars.push(("WORK_DIR".into(), folder(wsl, dirs.work)));
    if wsl {
        let mut names: Vec<&str> = env.keys().map(String::as_str).collect();
        names.extend(["MODULE_DIR", "LESSON_DIR", "WORK_DIR"]);
        vars.push(("WSLENV".into(), wslenv(inherited_wslenv, &names).into()));
        // `wsl.exe`'s own messages in UTF-8 where it knows the variable
        // (older builds ignore it; `wsl::output_text` reads UTF-16 then).
        // For `wsl.exe` only: not in `WSLENV`, so Linux never sees it.
        vars.push(("WSL_UTF8".into(), "1".into()));
    }
    Launch { argv, env: vars }
}

/// macOS and Linux: the command as written, variables expanded to the
/// native folders.
pub fn plan_native(argv: &[String], env: &BTreeMap<String, String>, dirs: Dirs) -> Launch {
    build(argv, false, env, dirs, None)
}

/// How Windows runs `argv`: the mapped argv (`wsl::map_for_windows`) and
/// whether it goes to WSL. The one place that decides, shared by
/// [`plan_windows`] and `platform::resolve_program`.
pub(super) fn route(argv: &[String], has_py: bool, distro: Option<&str>) -> (Vec<String>, bool) {
    let mapped = map_for_windows(argv, has_py, distro);
    let wsl = argv.first().map(String::as_str) == Some("sh")
        && mapped.first().map(String::as_str) == Some("wsl.exe");
    (mapped, wsl)
}

/// Windows. The program is mapped first (`wsl::map_for_windows`); only when
/// that sends `sh` to WSL do the folders take their `/mnt/...` form and
/// `WSLENV` carry the variables across, since WSL gets none of the Windows
/// environment otherwise. `inherited_wslenv` is the app's own `WSLENV`.
pub fn plan_windows(
    argv: &[String],
    env: &BTreeMap<String, String>,
    dirs: Dirs,
    has_py: bool,
    distro: Option<&str>,
    inherited_wslenv: Option<&str>,
) -> Launch {
    let (mapped, wsl) = route(argv, has_py, distro);
    build(&mapped, wsl, env, dirs, inherited_wslenv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn s(a: &[&str]) -> Vec<String> {
        a.iter().map(|x| x.to_string()).collect()
    }

    fn os(a: &[&str]) -> Vec<OsString> {
        a.iter().map(OsString::from).collect()
    }

    fn dirs() -> (PathBuf, PathBuf, PathBuf) {
        (
            PathBuf::from(r"C:\Users\a\m"),
            PathBuf::from(r"C:\Users\a\m\lesson"),
            PathBuf::from(r"D:\work\m"),
        )
    }

    fn var<'a>(l: &'a Launch, k: &str) -> Option<&'a OsString> {
        l.env.iter().find(|(n, _)| n == k).map(|(_, v)| v)
    }

    #[test]
    fn only_the_named_variables_expand_anywhere_in_a_string() {
        let (m, l, w) = dirs();
        let d = Dirs {
            module: &m,
            lesson: &l,
            work: &w,
        };
        let x = |t: &str| expand(t, d, false);
        assert_eq!(
            x("luafile $LESSON_DIR/c.lua"),
            OsString::from(r"luafile C:\Users\a\m\lesson/c.lua")
        );
        assert_eq!(
            x("$OTHER $LESSON_DIRS $ $"),
            OsString::from("$OTHER $LESSON_DIRS $ $")
        );
        assert_eq!(x("cost$"), OsString::from("cost$"));
        assert_eq!(
            expand("é$WORK_DIR€", d, true),
            OsString::from("é/mnt/d/work/m€")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_not_utf8_survives() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let bad = PathBuf::from(OsString::from_vec(b"/tmp/\xff".to_vec()));
        let d = Dirs {
            module: &bad,
            lesson: &bad,
            work: &bad,
        };
        let got = expand("a $LESSON_DIR b", d, false);
        assert_eq!(got.as_bytes(), b"a /tmp/\xff b");
    }

    #[test]
    fn native_launch_expands_args_and_env_and_sets_the_folders() {
        let (m, l, w) = dirs();
        let d = Dirs {
            module: &m,
            lesson: &l,
            work: &w,
        };
        let env = BTreeMap::from([("LOG".to_string(), "$LESSON_DIR/log".to_string())]);
        let got = plan_native(&s(&["sh", "-c", "x $WORK_DIR"]), &env, d);
        assert_eq!(got.argv, os(&["sh", "-c", r"x D:\work\m"]));
        assert_eq!(var(&got, "LOG").unwrap(), r"C:\Users\a\m\lesson/log");
        assert_eq!(var(&got, "MODULE_DIR").unwrap(), r"C:\Users\a\m");
        assert!(var(&got, "WSLENV").is_none());
    }

    #[test]
    fn the_shipped_sh_pattern_reaches_wsl_in_wsl_form() {
        let (m, l, w) = dirs();
        let d = Dirs {
            module: &m,
            lesson: &l,
            work: &w,
        };
        let run = s(&["sh", "-c", r#"exec sh "$LESSON_DIR/check.sh""#]);
        let env = BTreeMap::from([("LOG".to_string(), "$LESSON_DIR/log".to_string())]);
        let got = plan_windows(
            &run,
            &env,
            d,
            true,
            Some("Debian"),
            Some("FOO/p:WORK_DIR/p:LOG/u:KEEP/p"),
        );
        assert_eq!(
            got.argv,
            os(&[
                "wsl.exe",
                "-d",
                "Debian",
                "--exec",
                "sh",
                "-c",
                r#"exec sh "/mnt/c/Users/a/m/lesson/check.sh""#
            ])
        );
        assert_eq!(var(&got, "LOG").unwrap(), "/mnt/c/Users/a/m/lesson/log");
        assert_eq!(var(&got, "MODULE_DIR").unwrap(), "/mnt/c/Users/a/m");
        assert_eq!(var(&got, "WORK_DIR").unwrap(), "/mnt/d/work/m");
        assert_eq!(
            var(&got, "WSLENV").unwrap(),
            "FOO/p:KEEP/p:LOG:MODULE_DIR:LESSON_DIR:WORK_DIR"
        );
        assert_eq!(var(&got, "WSL_UTF8").unwrap(), "1");
    }

    #[test]
    fn without_wsl_or_for_other_programs_the_forms_stay_native() {
        let (m, l, w) = dirs();
        let d = Dirs {
            module: &m,
            lesson: &l,
            work: &w,
        };
        let none = BTreeMap::new();
        let no_distro = plan_windows(&s(&["sh", "-c", "$LESSON_DIR"]), &none, d, true, None, None);
        assert_eq!(no_distro.argv, os(&["sh", "-c", r"C:\Users\a\m\lesson"]));
        assert!(var(&no_distro, "WSLENV").is_none());
        assert!(var(&no_distro, "WSL_UTF8").is_none());
        let py = plan_windows(
            &s(&["python3", "$LESSON_DIR/c.py"]),
            &none,
            d,
            true,
            Some("U"),
            None,
        );
        assert_eq!(py.argv, os(&["py", "-3", r"C:\Users\a\m\lesson/c.py"]));
        assert!(var(&py, "WSLENV").is_none());
        assert!(var(&py, "WSL_UTF8").is_none());
        assert_eq!(var(&py, "WORK_DIR").unwrap(), r"D:\work\m");
    }

    #[test]
    fn wslenv_appends_without_repeating() {
        assert_eq!(wslenv(None, &["A", "B"]), "A:B");
        assert_eq!(wslenv(Some("A/u:C"), &["A", "B"]), "C:A:B");
        assert_eq!(wslenv(Some("C/p:A"), &["A"]), "C/p:A");
        assert_eq!(wslenv(Some(""), &[]), "");
    }
}
