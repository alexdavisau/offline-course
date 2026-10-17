//! Runs the POSIX sh tests that sit next to `modules/shell/_lib/shellcheck.sh`,
//! under every shell that's installed: `sh` always, `bash` and `dash` when present.

use std::process::Command;

#[test]
fn shellcheck_helper_tests_pass() {
    let root = env!("CARGO_MANIFEST_DIR");
    let mut ran = 0;
    for shell in ["sh", "bash", "dash"] {
        let out = match Command::new(shell)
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
