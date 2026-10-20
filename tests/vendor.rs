//! Every vendored file under `web/vendor/` is byte-for-byte what
//! `web/vendor/VERSIONS.txt` records (Plan 2d Task 8, P29): this recomputes
//! each file's SHA-256 and compares it with the recorded value. In Rust,
//! so a machine without Node can't skip it. Every file in `web/vendor/`
//! must be listed, so nothing is vendored without a record.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

fn vendor_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("web/vendor")
}

/// `(hex, path under web/vendor/)` for each `  sha256 <hex>  <path>` line.
fn recorded() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(vendor_dir().join("VERSIONS.txt")).unwrap();
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix("sha256 "))
        .map(|rest| {
            let (hex, path) = rest
                .split_once("  ")
                .unwrap_or_else(|| panic!("a sha256 line is `sha256 <hex>  <path>`: {rest}"));
            (hex.trim().to_string(), path.trim().to_string())
        })
        .collect()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn files_under(dir: &Path, base: &Path, out: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, base, out);
        } else {
            let rel = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel);
        }
    }
}

#[test]
fn vendor_hashes_match() {
    let rows = recorded();
    assert!(
        rows.iter().any(|(_, p)| p == "qrcode/qrcode.js"),
        "VERSIONS.txt records the QR generator (A1)"
    );
    for (want, path) in &rows {
        let bytes = std::fs::read(vendor_dir().join(path))
            .unwrap_or_else(|e| panic!("web/vendor/{path} is listed in VERSIONS.txt: {e}"));
        let got = hex(&Sha256::digest(&bytes));
        assert_eq!(
            &got, want,
            "web/vendor/{path} differs from its recorded SHA-256"
        );
    }
}

#[test]
fn every_vendored_file_is_recorded() {
    let listed: BTreeSet<String> = recorded().into_iter().map(|(_, p)| p).collect();
    let mut present = BTreeSet::new();
    files_under(&vendor_dir(), &vendor_dir(), &mut present);
    present.remove("VERSIONS.txt");
    let unlisted: Vec<&String> = present.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "vendored without a VERSIONS.txt row: {unlisted:?}"
    );
}
