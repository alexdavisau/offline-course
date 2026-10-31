//! Course packages built at test time (Plan 2e Task 3): the neutral
//! fixture courses in `tests/fixtures_courses/`, zipped as Finder,
//! GitHub or a library would zip them, and hostile zips made by writing a
//! valid one and patching its headers. No zip is ever committed.
#![allow(dead_code)]

use std::fs;
use std::io::{Cursor, Write};
use std::path::Path;

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

/// A course's files: each `/`-separated path and its bytes.
pub type Files = Vec<(String, Vec<u8>)>;

pub const FIXTURES: &str = "tests/fixtures_courses";

/// Every file under `dir` as `(relative path, bytes)`, sorted.
pub fn read_tree(dir: &Path) -> Files {
    fn walk(root: &Path, dir: &Path, out: &mut Files) {
        for e in fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if e.file_type().unwrap().is_dir() {
                walk(root, &p, out);
            } else {
                // `/`-separated on every OS, as package paths are.
                let rel = p
                    .strip_prefix(root)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                out.push((rel, fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// A fixture course's files.
pub fn course(name: &str) -> Files {
    read_tree(&Path::new(FIXTURES).join(name))
}

/// `files` with `version` in `module.toml`.
pub fn versioned(mut files: Files, version: &str) -> Files {
    for (p, b) in &mut files {
        if p == "module.toml" {
            let text = String::from_utf8(b.clone()).unwrap();
            let line = text.lines().find(|l| l.starts_with("version")).unwrap();
            *b = text
                .replace(line, &format!("version = \"{version}\""))
                .into_bytes();
        }
    }
    files
}

/// `files` with `path` set to `text` (added if new).
pub fn with(mut files: Files, path: &str, text: &str) -> Files {
    files.retain(|(p, _)| p != path);
    files.push((path.to_string(), text.as_bytes().to_vec()));
    files.sort();
    files
}

/// One entry to write.
pub enum Entry<'a> {
    File(&'a str, &'a [u8]),
    Dir(&'a str),
    Link(&'a str, &'a str),
}

pub fn deflated() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
}

pub fn stored() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Stored)
}

/// A zip of `entries`, files written with `opts`.
pub fn zip_entries(entries: &[Entry<'_>], opts: SimpleFileOptions) -> Vec<u8> {
    let mut w = ZipWriter::new(Cursor::new(Vec::new()));
    for e in entries {
        match e {
            Entry::File(name, bytes) => {
                w.start_file(*name, opts).unwrap();
                w.write_all(bytes).unwrap();
            }
            Entry::Dir(name) => w.add_directory(*name, opts).unwrap(),
            Entry::Link(name, target) => w.add_symlink(*name, *target, opts).unwrap(),
        }
    }
    w.finish().unwrap().into_inner()
}

/// A zip of each `(prefix, files)`: every file at `prefix` + its path,
/// deflated, with a folder entry for the prefix, then `extra`.
pub fn zip_courses(courses: &[(&str, &Files)], extra: &[Entry<'_>]) -> Vec<u8> {
    let mut names: Vec<(String, &[u8])> = Vec::new();
    for (prefix, files) in courses {
        for (p, b) in files.iter() {
            names.push((format!("{prefix}{p}"), b.as_slice()));
        }
    }
    let mut entries: Vec<Entry<'_>> = Vec::new();
    for (prefix, _) in courses {
        if !prefix.is_empty() {
            entries.push(Entry::Dir(prefix));
        }
    }
    for (n, b) in &names {
        entries.push(Entry::File(n, b));
    }
    for e in extra {
        entries.push(match e {
            Entry::File(n, b) => Entry::File(n, b),
            Entry::Dir(n) => Entry::Dir(n),
            Entry::Link(n, t) => Entry::Link(n, t),
        });
    }
    zip_entries(&entries, deflated())
}

/// A zip holding one fixture course at `prefix`.
pub fn zip_course(prefix: &str, files: &Files) -> Vec<u8> {
    zip_courses(&[(prefix, files)], &[])
}

/// Each local header (`PK\x03\x04`) and central-directory header
/// (`PK\x01\x02`) for the entry `name`, as (offset, is_central).
fn headers(b: &[u8], name: &str) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let sig = &b[i..i + 4];
        let (central, name_at, len_at) = if sig == b"PK\x03\x04" {
            (false, 30, 26)
        } else if sig == b"PK\x01\x02" {
            (true, 46, 28)
        } else {
            i += 1;
            continue;
        };
        if i + name_at <= b.len() {
            let n = u16::from_le_bytes([b[i + len_at], b[i + len_at + 1]]) as usize;
            if b.get(i + name_at..i + name_at + n) == Some(name.as_bytes()) {
                out.push((i, central));
            }
        }
        i += 4;
    }
    assert!(out.len() >= 2, "no headers for {name}");
    out
}

fn put_u16(b: &mut [u8], at: usize, v: u16) {
    b[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_u32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// Sets the entry's general-purpose flag bits in both headers.
pub fn set_flags(b: &mut [u8], name: &str, bits: u16) {
    for (at, central) in headers(b, name) {
        let f = at + if central { 8 } else { 6 };
        let v = u16::from_le_bytes([b[f], b[f + 1]]) | bits;
        put_u16(b, f, v);
    }
}

/// Sets the entry's compression method in both headers.
pub fn set_method(b: &mut [u8], name: &str, method: u16) {
    for (at, central) in headers(b, name) {
        put_u16(b, at + if central { 10 } else { 8 }, method);
    }
}

/// Sets the entry's declared uncompressed size in both headers (and its
/// compressed size too when `both`).
pub fn set_size(b: &mut [u8], name: &str, size: u32, both: bool) {
    for (at, central) in headers(b, name) {
        let (c, u) = if central { (20, 24) } else { (18, 22) };
        put_u32(b, at + u, size);
        if both {
            put_u32(b, at + c, size);
        }
    }
}

/// Sets the Unix mode in the entry's external attributes (central
/// directory only; a Unix "made by").
pub fn set_mode(b: &mut [u8], name: &str, mode: u32) {
    for (at, central) in headers(b, name) {
        if central {
            b[at + 5] = 3;
            put_u32(b, at + 38, mode << 16);
        }
    }
}

/// Renames the entry `from` to `to` (same length) in both headers.
pub fn rename(b: &mut [u8], from: &str, to: &str) {
    assert_eq!(from.len(), to.len());
    for (at, central) in headers(b, from) {
        let n = at + if central { 46 } else { 30 };
        b[n..n + to.len()].copy_from_slice(to.as_bytes());
    }
}

/// `n` bytes that don't compress (a fixed linear congruential sequence).
pub fn noise(n: usize, seed: u32) -> Vec<u8> {
    let mut x = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (x >> 24) as u8
        })
        .collect()
}

/// How a [`many_entries`] zip ends.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// A plain end record holding the real count (`n` < 65,536).
    Zip32,
    /// The zip64 end record and its locator, the plain one saying 0xFFFF.
    Zip64,
    /// A plain end record saying 0xFFFF and no zip64 record at all.
    Zip32Sentinel,
}

/// A zip of `n` empty stored files named by their index in hex, written
/// by hand (the crate's writer would hold every entry in memory): the
/// smallest headers a reader accepts, then the end records `ending` names.
pub fn many_entries(n: usize, ending: Ending) -> Vec<u8> {
    let mut out = Vec::with_capacity(n * 90 + 200);
    let mut cd = Vec::with_capacity(n * 52);
    let u16le = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let u32le = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    let u64le = |v: &mut Vec<u8>, x: u64| v.extend_from_slice(&x.to_le_bytes());
    for i in 0..n {
        let name = format!("{i:x}");
        let offset = out.len() as u32;
        u32le(&mut out, 0x0403_4b50);
        for x in [20u16, 0, 0, 0, 0] {
            u16le(&mut out, x); // version, flags, method, time, date
        }
        for _ in 0..3 {
            u32le(&mut out, 0); // crc, compressed, size
        }
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        u32le(&mut cd, 0x0201_4b50);
        for x in [20u16, 20, 0, 0, 0, 0] {
            u16le(&mut cd, x); // made by, needed, flags, method, time, date
        }
        for _ in 0..3 {
            u32le(&mut cd, 0);
        }
        u16le(&mut cd, name.len() as u16);
        for _ in 0..4 {
            u16le(&mut cd, 0); // extra, comment, disk, internal attributes
        }
        u32le(&mut cd, 0); // external attributes
        u32le(&mut cd, offset);
        cd.extend_from_slice(name.as_bytes());
    }
    let cd_start = out.len() as u64;
    let cd_size = cd.len() as u64;
    out.extend_from_slice(&cd);
    if ending == Ending::Zip64 {
        let record = out.len() as u64;
        u32le(&mut out, 0x0606_4b50);
        u64le(&mut out, 44);
        u16le(&mut out, 45);
        u16le(&mut out, 45);
        u32le(&mut out, 0);
        u32le(&mut out, 0);
        u64le(&mut out, n as u64);
        u64le(&mut out, n as u64);
        u64le(&mut out, cd_size);
        u64le(&mut out, cd_start);
        u32le(&mut out, 0x0706_4b50);
        u32le(&mut out, 0);
        u64le(&mut out, record);
        u32le(&mut out, 1);
    }
    let count = match ending {
        Ending::Zip32 => u16::try_from(n).expect("a zip32 count fits in 16 bits"),
        _ => u16::MAX,
    };
    u32le(&mut out, 0x0605_4b50);
    for x in [0u16, 0, count, count] {
        u16le(&mut out, x);
    }
    u32le(&mut out, cd_size as u32);
    u32le(&mut out, cd_start as u32);
    u16le(&mut out, 0);
    out
}
