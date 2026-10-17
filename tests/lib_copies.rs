//! Decision 14: helpers stay one copy per module, and copies of the same helper are kept
//! byte-identical. Each case module carries the case check engine, `_lib/casecheck.py`;
//! what differs per case (its seed, clue tables and accusation patterns) lives in `_lib/clues.py`.

use std::fs;
use std::path::Path;

fn read(path: &str) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn casecheck_engine_is_identical_in_every_case() {
    let copies = [
        "modules/case-0/_lib/casecheck.py",
        "modules/case-1/_lib/casecheck.py",
    ];
    let first = read(copies[0]);
    for other in &copies[1..] {
        assert!(
            read(other) == first,
            "{other} differs from {}: change the engine in both copies (case tables go in _lib/clues.py)",
            copies[0]
        );
    }
}

#[test]
fn casecheck_engine_holds_no_case_tables() {
    // The engine names no seed: each case's clues.py does.
    let engine = String::from_utf8(read("modules/case-0/_lib/casecheck.py")).unwrap();
    for seed in ["boardpack.sql", "dashboard.sql"] {
        assert!(
            !engine.contains(seed),
            "casecheck.py mentions {seed}: move it to clues.py"
        );
    }
    for module in ["case-0", "case-1"] {
        read(&format!("modules/{module}/_lib/clues.py"));
    }
}
