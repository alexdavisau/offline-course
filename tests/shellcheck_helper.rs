//! Runs the POSIX sh tests that sit next to `modules/shell/_lib/shellcheck.sh`,
//! under every shell that's installed: `sh` always; `bash`, `dash` and `zsh` when present.

#![cfg(feature = "local")]

use std::process::Command;

#[test]
fn shellcheck_helper_tests_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut ran = 0;
    // zsh -f: no startup files, like the course shell.
    for (shell, flags) in [
        ("sh", &[][..]),
        ("bash", &[]),
        ("dash", &[]),
        ("zsh", &["-f"]),
    ] {
        // PATH set on the command itself: Rust then searches it before System32 on Windows,
        // whose bash.exe is the WSL launcher, not Git Bash.
        let out = match Command::new(shell)
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .args(flags)
            .arg("modules/shell/_lib/test_shellcheck.sh")
            .current_dir(root)
            .output()
        {
            Ok(o) => o,
            Err(_) if shell != "sh" => continue,
            Err(e) => panic!("sh should run: {e}"),
        };
        assert!(
            out.status.success(),
            "{shell}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        ran += 1;
    }
    assert!(ran >= 1);
}
