//! Decision 14: helpers stay one copy per module, and copies of the same helper are kept
//! byte-identical. Each case module carries the case check engine, `_lib/casecheck.py`;
//! what differs per case (its seed, clue tables and accusation patterns) lives in `_lib/clues.py`.

use std::fs;
use std::path::Path;

fn read(path: &str) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Every module whose module.toml says kind = "case", as "modules/<dir>".
fn case_modules() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let mut found: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| {
            let dir = e.ok()?.path();
            let text = fs::read_to_string(dir.join("module.toml")).ok()?;
            let manifest: toml::Value = toml::from_str(&text).ok()?;
            let name = dir.file_name()?.to_str()?.to_string();
            (manifest.get("kind")?.as_str()? == "case").then(|| format!("modules/{name}"))
        })
        .collect();
    found.sort();
    found
}

#[test]
fn casecheck_engine_is_identical_in_every_case() {
    let cases = case_modules();
    assert!(
        cases.len() >= 2,
        "expected at least two case modules, found {cases:?}"
    );
    let first = read(&format!("{}/_lib/casecheck.py", cases[0]));
    for other in &cases[1..] {
        assert!(
            read(&format!("{other}/_lib/casecheck.py")) == first,
            "{other}/_lib/casecheck.py differs from {}/_lib/casecheck.py: change the engine in every copy (case tables go in _lib/clues.py)",
            cases[0]
        );
    }
}

#[test]
fn casecheck_engine_holds_no_case_tables() {
    // The engine names no seed: each case's clues.py does, as SEED = "<file>".
    let cases = case_modules();
    let engine = String::from_utf8(read(&format!("{}/_lib/casecheck.py", cases[0]))).unwrap();
    for module in &cases {
        let clues = String::from_utf8(read(&format!("{module}/_lib/clues.py"))).unwrap();
        let seed = clues
            .lines()
            .find_map(|l| l.strip_prefix("SEED = \""))
            .and_then(|l| l.strip_suffix('"'))
            .unwrap_or_else(|| panic!("{module}/_lib/clues.py has no SEED = \"…\" line"));
        assert!(
            !engine.contains(seed),
            "casecheck.py mentions {seed}: move it to {module}/_lib/clues.py"
        );
    }
}

/// A Neovim config module's `_lib/nvimcheck.lua` is AUTHORING §8.2's
/// reference copy, which `tests/fixtures_nvim/nvimcfg` runs: a module copies
/// it unchanged, so its checks keep the tested fail-closed behaviour.
#[test]
fn nvimcheck_is_the_tested_reference_in_every_module() {
    let reference = read("tests/fixtures_nvim/nvimcfg/_lib/nvimcheck.lua");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    for e in fs::read_dir(&root).unwrap() {
        let copy = e.unwrap().path().join("_lib/nvimcheck.lua");
        if copy.exists() {
            assert!(
                fs::read(&copy).unwrap() == reference,
                "{} differs from tests/fixtures_nvim/nvimcfg/_lib/nvimcheck.lua: copy the reference unchanged (AUTHORING §8.2)",
                copy.display()
            );
        }
    }
}

/// Every module that ships `_lib/checkkit.py` ships the same bytes, so a fix
/// to one copy reaches them all and `test_checkkit.py`, which runs on the
/// python module's copy, speaks for every copy. Security practitioner's
/// `_lib/cryptocheck.py` also calls checkkit's private `_parse` and `_stop`:
/// a change to either must be made in every copy, and checked against it.
#[test]
fn checkkit_is_identical_in_every_copy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let mut copies: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| {
            let dir = e.ok()?.path();
            let name = dir.file_name()?.to_str()?.to_string();
            dir.join("_lib/checkkit.py")
                .exists()
                .then(|| format!("modules/{name}/_lib/checkkit.py"))
        })
        .collect();
    copies.sort();
    for module in [
        "python",
        "security-practitioner-1",
        "security-practitioner-3",
        "security-practitioner-4",
        "vim",
    ] {
        let path = format!("modules/{module}/_lib/checkkit.py");
        assert!(copies.contains(&path), "{path} missing from {copies:?}");
    }
    let first = read(&copies[0]);
    for other in &copies[1..] {
        assert!(
            read(other) == first,
            "{other} differs from {}: change checkkit in every copy",
            copies[0]
        );
    }
}

/// Part 4's `_lib/scriptrun.sh` is part 3's with its own header, its own
/// temporary-folder name (`sp4` for `sp3`) and without `refusal_printed`,
/// which only part 3's leaver project uses. Past those, a fix to one must be
/// made in the other.
#[test]
fn scriptrun_is_shared_by_parts_3_and_4() {
    fn normalised(path: &str) -> String {
        let text = String::from_utf8(read(path)).unwrap();
        let body: Vec<&str> = text.lines().skip(3).collect();
        let mut body = body.join("\n").replace("trainer-sp3-", "trainer-spN-");
        body = body.replace("trainer-sp4-", "trainer-spN-");
        if let Some(start) = body.find("\n# refusal_printed:") {
            let end = start + body[start..].find("\n}\n").expect("refusal_printed ends") + 3;
            body.replace_range(start..end, "");
        }
        body
    }
    let three = normalised("modules/security-practitioner-3/_lib/scriptrun.sh");
    let four = normalised("modules/security-practitioner-4/_lib/scriptrun.sh");
    assert!(
        !three.contains("refusal_printed") && three.contains("trainer-spN-check"),
        "the normalising missed part 3's differences"
    );
    assert_eq!(three, four, "change scriptrun.sh in both parts 3 and 4");
}
