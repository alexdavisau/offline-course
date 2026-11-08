//! Plan 2e Task 3: reading a course package (a zip) into course bundles,
//! and refusing hostile ones. Every zip is built here, at test time.

#[path = "support/zips.rs"]
mod zips;

use trainer::courses::package::{self, Package, MAX_FILES, MAX_PACKAGE_FILES};
use trainer::diag::Diagnostic;
use zips::*;

fn read(b: &[u8]) -> Package {
    package::read(b).unwrap_or_else(|d| panic!("{}", lines(&d)))
}

fn refused(b: &[u8]) -> String {
    match package::read(b) {
        Ok(p) => panic!(
            "accepted: {:?}",
            p.bundles.iter().map(|b| &b.id).collect::<Vec<_>>()
        ),
        Err(d) => lines(&d),
    }
}

fn lines(d: &[Diagnostic]) -> String {
    d.iter().map(|d| format!("{d}\n")).collect()
}

fn paths(b: &package::Bundle) -> Vec<&str> {
    b.files.iter().map(|(p, _)| p.as_str()).collect()
}

/// A valid course zipped under `prefix`, plus `extra` entries.
fn with_extra(prefix: &str, extra: &[Entry<'_>]) -> Vec<u8> {
    zip_courses(&[(prefix, &course("greet"))], extra)
}

#[test]
fn package_reads_finder_zip_and_github_zipball() {
    let greet = course("greet");
    // Finder (`ditto -c -k --keepParent`): one wrapper folder, `__MACOSX/`
    // AppleDouble files, a `.DS_Store`.
    let finder = zip_courses(
        &[("MyCourse/", &greet)],
        &[
            Entry::File("MyCourse/.DS_Store", b"\0\0\0\x01Bud1"),
            Entry::Dir("__MACOSX/"),
            Entry::File("__MACOSX/MyCourse/._module.toml", b"\0\x05\x16\x07"),
            Entry::File("__MACOSX/MyCourse/01-basics/._lesson.md", b"\0\x05\x16\x07"),
        ],
    );
    let p = read(&finder);
    assert_eq!(p.bundles.len(), 1);
    let b = &p.bundles[0];
    assert_eq!((b.id.as_str(), b.version.as_str()), ("greet", "1.0.0"));
    assert_eq!(b.folder, "MyCourse");
    let mut want: Vec<&str> = greet.iter().map(|(p, _)| p.as_str()).collect();
    want.sort();
    let mut got = paths(b);
    got.sort();
    assert_eq!(got, want);
    // The bytes are the course's own.
    for (path, bytes) in &b.files {
        let orig = &greet.iter().find(|(p, _)| p == path).unwrap().1;
        assert_eq!(bytes, orig, "{path}");
    }
    assert!(
        p.skipped.contains(&"__MACOSX/".to_string()),
        "{:?}",
        p.skipped
    );
    assert!(
        p.skipped.contains(&"MyCourse/.DS_Store".to_string()),
        "{:?}",
        p.skipped
    );
    assert!(
        !p.skipped.iter().any(|s| s.contains("._module")),
        "{:?}",
        p.skipped
    );

    // A GitHub zipball of a one-course repo: `<owner>-<repo>-<sha>/`.
    let ball = zip_courses(
        &[("octo-greet-7fd1a60/", &greet)],
        &[Entry::File("octo-greet-7fd1a60/README.md", b"# Greet\n")],
    );
    let p = read(&ball);
    assert_eq!(p.bundles.len(), 1);
    assert_eq!(p.bundles[0].id, "greet");
    assert_eq!(p.bundles[0].folder, "octo-greet-7fd1a60");
    // A course at the top is the whole repo: its README is a course file.
    assert!(paths(&p.bundles[0]).contains(&"README.md"));
    assert!(p.skipped.is_empty(), "{:?}", p.skipped);

    // No wrapper at all: the course's files at the top.
    let p = read(&zip_course("", &greet));
    assert_eq!(p.bundles[0].folder, "");
    assert_eq!(p.bundles[0].files.len(), greet.len());
}

#[test]
fn package_reads_library_with_modules_folder() {
    let (greet, notes) = (course("greet"), course("notes"));
    // A GitHub library: modules under `modules/`, repo files beside them.
    let lib = zip_courses(
        &[
            ("octo-lib-abc123/modules/greet/", &greet),
            ("octo-lib-abc123/modules/notes/", &notes),
        ],
        &[
            Entry::File("octo-lib-abc123/README.md", b"# Library\n"),
            Entry::File("octo-lib-abc123/LICENSE", b"MIT\n"),
        ],
    );
    let p = read(&lib);
    let ids: Vec<&str> = p.bundles.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["greet", "notes"]);
    assert_eq!(p.bundles[0].folder, "octo-lib-abc123/modules/greet");
    assert_eq!(p.bundles[1].files.len(), notes.len());
    assert_eq!(
        p.skipped,
        ["octo-lib-abc123/README.md", "octo-lib-abc123/LICENSE"]
    );

    // Course folders at depth 1 (no wrapper: two folders at the top).
    let flat = zip_courses(&[("greet/", &greet), ("notes/", &notes)], &[]);
    let ids: Vec<String> = read(&flat).bundles.into_iter().map(|b| b.id).collect();
    assert_eq!(ids, ["greet", "notes"]);

    // A GitHub source's `path`.
    let deep = zip_courses(
        &[
            ("octo-lib-abc123/courses/modules/greet/", &greet),
            ("octo-lib-abc123/other/", &notes),
        ],
        &[],
    );
    let p = package::read_under(&deep, "courses").unwrap();
    assert_eq!(p.bundles.len(), 1);
    assert_eq!(p.bundles[0].id, "greet");
    assert!(p
        .skipped
        .iter()
        .all(|s| s.starts_with("octo-lib-abc123/other/")));

    // Only one wrapper is stripped: a course two folders down isn't found.
    let nested = zip_courses(&[("outer/inner/greet/", &greet)], &[]);
    let why = refused(&nested);
    assert!(why.contains("holds no course"), "{why}");

    // A course folder named `modules` holds its own `modules/` folder.
    let inner = zip_courses(
        &[("lib/modules/", &greet), ("lib/modules/notes/", &notes)],
        &[],
    );
    let p = read(&inner);
    assert_eq!(p.bundles.len(), 1);
    assert_eq!(p.bundles[0].id, "greet");
    assert!(paths(&p.bundles[0]).contains(&"notes/module.toml"));

    // Two folders holding the same id.
    let twice = zip_courses(&[("a/", &greet), ("b/", &greet)], &[]);
    let why = refused(&twice);
    assert!(why.contains("both hold the course greet"), "{why}");
}

#[test]
fn package_skips_repo_files_and_dotfiles() {
    let greet = course("greet");
    let ball = zip_courses(
        &[("octo-lib-1a2b3c/modules/greet/", &greet)],
        &[
            Entry::File("octo-lib-1a2b3c/README.md", b"# Library\n"),
            Entry::File("octo-lib-1a2b3c/.gitignore", b"target/\n"),
            Entry::File("octo-lib-1a2b3c/.github/workflows/ci.yml", b"on: push\n"),
            Entry::File(
                "octo-lib-1a2b3c/modules/greet/01-basics/01-hello/.gitkeep",
                b"",
            ),
            Entry::File(
                "octo-lib-1a2b3c/modules/greet/.editorconfig",
                b"root = true\n",
            ),
            Entry::File(
                "octo-lib-1a2b3c/modules/greet/_lib/__pycache__/greetkit.cpython-313.pyc",
                b"\x0d\x0d",
            ),
        ],
    );
    let p = read(&ball);
    assert_eq!(p.bundles.len(), 1);
    let b = &p.bundles[0];
    let mut skipped = b.skipped.clone();
    skipped.sort();
    assert_eq!(
        skipped,
        [
            "octo-lib-1a2b3c/modules/greet/.editorconfig",
            "octo-lib-1a2b3c/modules/greet/01-basics/01-hello/.gitkeep",
            "octo-lib-1a2b3c/modules/greet/_lib/__pycache__/greetkit.cpython-313.pyc",
        ]
    );
    let mut outside = p.skipped.clone();
    outside.sort();
    assert_eq!(
        outside,
        [
            "octo-lib-1a2b3c/.github/workflows/ci.yml",
            "octo-lib-1a2b3c/.gitignore",
            "octo-lib-1a2b3c/README.md",
        ]
    );
    // A solution's `.removed` list is the one dotfile kept.
    assert!(paths(b).contains(&"solutions/01-basics/03-tidy/.removed"));
    assert!(!paths(b)
        .iter()
        .any(|p| p.contains(".git") || p.contains("__pycache__")));
}

#[test]
fn package_rejects_traversal_paths() {
    for (name, why) in [
        ("../evil.txt", "`.` or `..`"),
        ("greet/../../up.txt", "`.` or `..`"),
        ("greet/./x.txt", "`.` or `..`"),
        ("/abs.txt", "absolute"),
        ("/greet/x.txt", "absolute"),
        ("greet\\x.txt", "backslash"),
        ("..\\win.txt", "backslash"),
        ("C:/drive.txt", "drive letter"),
        ("C:drive.txt", "drive letter"),
        ("greet//x.txt", "empty part"),
        ("greet/x\u{1}.txt", "control character"),
    ] {
        let z = with_extra("greet/", &[Entry::File(name, b"x")]);
        let d = package::read(&z).expect_err(name);
        let text = lines(&d);
        assert!(text.contains(why), "{name}: {text}");
        // The diagnostic names the entry as written (escaped when hostile).
        assert!(
            d.iter()
                .any(|d| d.file.to_string_lossy().contains(&format!("{name:?}"))
                    || d.file.to_string_lossy() == name),
            "{name}: {d:?}"
        );
        assert!(!text.contains('\u{1}'), "{text:?}");
    }
    // A folder entry is held to the same rules.
    let z = with_extra("greet/", &[Entry::Dir("../up/")]);
    assert!(refused(&z).contains("`.` or `..`"));
}

#[test]
fn package_rejects_symlink_entries() {
    // A symlink entry, as Finder (`ditto`) and `git archive` write them.
    for target in ["/etc/passwd", "../module.toml", "lesson.md"] {
        let z = with_extra("greet/", &[Entry::Link("greet/01-basics/link.md", target)]);
        let why = refused(&z);
        assert!(
            why.contains("greet/01-basics/link.md: this entry is a symbolic link"),
            "{why}"
        );
    }
    // Any Unix type but a plain file or folder: a FIFO, a device, a socket.
    for mode in [0o010644, 0o020644, 0o060644, 0o140755] {
        let mut z = with_extra("greet/", &[Entry::File("greet/odd", b"")]);
        set_mode(&mut z, "greet/odd", mode);
        let why = refused(&z);
        assert!(
            why.contains("neither a file nor a folder"),
            "{mode:o}: {why}"
        );
    }
    // A plain file marked executable is still a plain file.
    let mut z = with_extra("greet/", &[]);
    set_mode(&mut z, "greet/module.toml", 0o100755);
    assert_eq!(read(&z).bundles.len(), 1);
    // A folder bit on a file name, or a file bit on a folder name.
    let mut z = with_extra("greet/", &[]);
    set_mode(&mut z, "greet/module.toml", 0o040755);
    assert!(refused(&z).contains("a file and a folder at once"));
}

#[test]
fn package_rejects_size_and_ratio_bombs() {
    // Declared small, actually large (deflated): the crate refuses the overrun.
    let mut z = with_extra("greet/", &[Entry::File("greet/big.txt", &[b'a'; 2000])]);
    set_size(&mut z, "greet/big.txt", 10, false);
    let why = refused(&z);
    assert!(
        why.contains("greet/big.txt: this file can't be read"),
        "{why}"
    );
    // Declared large, actually short (deflated): the crate reads it without
    // error, so the reader compares the bytes it got.
    let mut z = with_extra("greet/", &[Entry::File("greet/short.txt", &[b'a'; 1000])]);
    set_size(&mut z, "greet/short.txt", 5000, false);
    let why = refused(&z);
    assert!(
        why.contains("greet/short.txt: this file holds 1000 bytes but the package says 5000"),
        "{why}"
    );
    // A stored entry whose sizes disagree.
    let mut z = zip_entries(
        &[Entry::File(
            "greet/module.toml",
            b"id = \"greet\"\nversion = \"1.0.0\"\n",
        )],
        stored(),
    );
    set_size(&mut z, "greet/module.toml", 5, false);
    assert!(refused(&z).contains("declares two different sizes"));

    // Declared over the 5 MB a file may be, before anything is read.
    let mut z = with_extra("greet/", &[Entry::File("greet/huge.bin", b"tiny")]);
    set_size(&mut z, "greet/huge.bin", 6 * 1024 * 1024, false);
    let why = refused(&z);
    assert!(
        why.contains("greet/huge.bin: this file is over 5 MB"),
        "{why}"
    );
    // Actually over it.
    let big = noise(5 * 1024 * 1024 + 1, 1);
    let z = zip_entries(
        &[
            Entry::File(
                "greet/module.toml",
                b"id = \"greet\"\nversion = \"1.0.0\"\n",
            ),
            Entry::File("greet/huge.bin", &big),
        ],
        stored(),
    );
    assert!(refused(&z).contains("over 5 MB"));

    // Over 20 MB in all: five files of 4.5 MB that don't compress.
    let parts: Vec<Vec<u8>> = (0..5).map(|i| noise(4_500_000, i)).collect();
    let names: Vec<String> = (0..5).map(|i| format!("greet/_data/{i}.bin")).collect();
    let mut entries = vec![Entry::File(
        "greet/module.toml",
        b"id = \"greet\"\nversion = \"1.0.0\"\n",
    )];
    for (n, b) in names.iter().zip(&parts) {
        entries.push(Entry::File(n, b));
    }
    let z = zip_entries(&entries, stored());
    assert!(z.len() < package::MAX_PACKAGE_BYTES);
    let why = refused(&z);
    assert!(
        why.contains("greet/'s course files come to more than 20 MB"),
        "{why}"
    );

    // 2,001 files in one course: the course is over the sync bundle's cap.
    let names: Vec<String> = (0..MAX_FILES)
        .map(|i| format!("greet/_data/{i}.txt"))
        .collect();
    let mut entries = vec![Entry::File(
        "greet/module.toml",
        b"id = \"greet\"\nversion = \"1.0.0\"\n",
    )];
    entries.extend(names.iter().map(|n| Entry::File(n, b"x")));
    let why = refused(&zip_entries(&entries, stored()));
    assert!(
        why.contains("greet/ has more than 2000 course files"),
        "{why}"
    );

    // A 100:1 bomb: 4 MB of zeros deflates to a few KB.
    let zeros = vec![0u8; 4 * 1024 * 1024];
    let why = refused(&with_extra(
        "greet/",
        &[Entry::File("greet/_data/zeros.bin", &zeros)],
    ));
    assert!(why.contains("expands more than 100 times"), "{why}");
    // Repetitive text under the floor is fine.
    let z = with_extra(
        "greet/",
        &[Entry::File("greet/_data/blank.txt", &[b' '; 4096])],
    );
    assert_eq!(read(&z).bundles.len(), 1);

    // Over the 25 MB a package may be.
    let why = refused(&vec![0u8; package::MAX_PACKAGE_BYTES + 1]);
    assert!(why.contains("over 25 MB"), "{why}");
}

#[test]
fn package_rejects_encrypted_and_unknown_methods() {
    let mut z = with_extra("greet/", &[]);
    set_flags(&mut z, "greet/module.toml", 1);
    let why = refused(&z);
    assert!(
        why.contains("greet/module.toml: this entry is encrypted"),
        "{why}"
    );
    // bzip2 (12), LZMA (14), zstd (93), AES (99), implode (6).
    for method in [12u16, 14, 93, 99, 6] {
        let mut z = with_extra("greet/", &[]);
        set_method(&mut z, "greet/module.toml", method);
        let why = refused(&z);
        assert!(
            why.contains("only stored and deflate are accepted"),
            "{method}: {why}"
        );
    }
    // Not a zip at all.
    assert!(refused(b"PK not really").contains("isn't a zip file"));
}

#[test]
fn package_rejects_duplicate_and_case_colliding_paths() {
    // The same name twice (the crate keeps only one, so it must be caught).
    let mut z = with_extra(
        "greet/",
        &[
            Entry::File("greet/one.txt", b"1"),
            Entry::File("greet/two.txt", b"2"),
        ],
    );
    rename(&mut z, "greet/two.txt", "greet/one.txt");
    let why = refused(&z);
    assert!(why.contains("the same path twice"), "{why}");
    // Two names differing only in case, as files or as folders.
    for (a, b) in [
        ("greet/notes.txt", "greet/Notes.txt"),
        ("greet/Dir/a.txt", "greet/dir/b.txt"),
        ("greet/x", "greet/X/y"),
        ("greet/X/y", "greet/x"),
    ] {
        let z = with_extra("greet/", &[Entry::File(a, b"1"), Entry::File(b, b"2")]);
        let why = refused(&z);
        assert!(why.contains("differ only in case"), "{a} {b}: {why}");
    }
    // A file that is also a folder, either way round, listed or implied.
    for extra in [
        [Entry::File("greet/x", b"1"), Entry::File("greet/x/y", b"2")],
        [Entry::File("greet/x/y", b"2"), Entry::File("greet/x", b"1")],
        [Entry::File("greet/x", b"1"), Entry::Dir("greet/x/")],
    ] {
        let why = refused(&with_extra("greet/", &extra));
        assert!(why.contains("both a file and a folder"), "{why}");
    }
}

#[test]
fn package_refuses_unicode_lookalike_and_bidi_names() {
    // Names a Mac would fold into one (case folding, NFC/NFD) or that
    // look like another: a course file's path must be ASCII.
    for extra in [
        vec![("greet/\u{130}x.txt", "1"), ("greet/ix.txt", "2")],
        vec![("greet/caf\u{e9}.md", "1"), ("greet/cafe\u{301}.md", "2")],
        vec![("greet/\u{df}.txt", "1"), ("greet/SS.txt", "2")],
        vec![("greet/\u{ff0e}\u{ff0e}/x.txt", "1")],
        vec![("greet/caf\u{e9}.md", "1")],
    ] {
        let entries: Vec<Entry<'_>> = extra
            .iter()
            .map(|(n, b)| Entry::File(n, b.as_bytes()))
            .collect();
        let why = refused(&with_extra("greet/", &entries));
        assert!(why.contains("outside ASCII"), "{extra:?}: {why}");
        // Shown escaped, never as the raw characters.
        assert!(why.is_ascii(), "{why}");
    }
    // A non-ASCII name that is never written (outside every course) is
    // only skipped.
    let z = zip_courses(
        &[("repo/modules/greet/", &course("greet"))],
        &[Entry::File("repo/docs/\u{65e5}\u{672c}.md", b"x")],
    );
    let p = read(&z);
    assert_eq!(p.bundles.len(), 1);
    assert!(
        p.skipped
            .contains(&"repo/docs/\u{65e5}\u{672c}.md".to_string()),
        "{:?}",
        p.skipped
    );
    // Bidi controls and other invisible formatting characters, in a
    // course or outside it: refused, and escaped in the diagnostic.
    for (name, shown) in [
        ("greet/evil\u{202e}dm.txt", "\\u{202e}"),
        ("greet/a\u{2066}b.md", "\\u{2066}"),
        ("greet/a\u{200b}b.md", "\\u{200b}"),
        ("greet/a\u{feff}b.md", "\\u{feff}"),
        ("repo/README\u{202a}.md", "\\u{202a}"),
    ] {
        let z = if name.starts_with("repo/") {
            zip_courses(
                &[("repo/modules/greet/", &course("greet"))],
                &[Entry::File(name, b"x")],
            )
        } else {
            with_extra("greet/", &[Entry::File(name, b"x")])
        };
        let why = refused(&z);
        assert!(
            why.contains("invisible formatting character"),
            "{name:?}: {why}"
        );
        assert!(why.contains(shown), "{name:?}: {why}");
        assert!(why.is_ascii(), "{name:?}: {why}");
    }
}

#[test]
fn package_entry_count_is_read_from_the_end_records() {
    use package::MAX_ENTRIES;
    let over = format!("more than {MAX_ENTRIES} entries");
    // Over the cap, as a plain count, as zip64, and as the 0xFFFF
    // sentinel with no zip64 record (the crate then reads 65,535).
    for (n, ending) in [
        (MAX_ENTRIES + 1, Ending::Zip32),
        (MAX_ENTRIES + 1, Ending::Zip64),
        (70_000, Ending::Zip32Sentinel),
    ] {
        let why = refused(&many_entries(n, ending));
        assert!(why.contains(&over), "{n}: {why}");
    }
    // At the cap the count passes, for either ending (and the package is
    // refused later, for holding no course).
    for ending in [Ending::Zip32, Ending::Zip64] {
        let why = refused(&many_entries(MAX_ENTRIES, ending));
        assert!(!why.contains(&over), "{why}");
        assert!(why.contains("holds no course"), "{why}");
    }
    // A real course written with zip64 records still reads.
    let greet = course("greet");
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (p, b) in &greet {
        use std::io::Write;
        w.start_file(format!("greet/{p}"), deflated().large_file(true))
            .unwrap();
        w.write_all(b).unwrap();
    }
    let z = w.finish().unwrap().into_inner();
    assert_eq!(read(&z).bundles[0].id, "greet");
}

/// The names of `n` courses `c0/` … under `modules/`, each a
/// `module.toml` plus `files` data files, and each course's `module.toml`.
fn library(n: usize, files: usize) -> (Vec<String>, Vec<Vec<u8>>) {
    let mut names = Vec::new();
    let mut tomls = Vec::new();
    for c in 0..n {
        names.push(format!("modules/c{c}/module.toml"));
        tomls.push(format!("id = \"c{c}\"\nversion = \"1.0.0\"\n").into_bytes());
        for i in 0..files {
            names.push(format!("modules/c{c}/_data/{i}.bin"));
        }
    }
    (names, tomls)
}

/// The caps split (2026-11-08): each course in a package is held to the
/// sync bundle's 2,000 files and 20 MB, so it stays syncable; the whole
/// package to 8,000 files and 80 MB of course files, so a library of many
/// courses fits in one.
#[test]
fn package_caps_are_per_course_and_for_the_whole_package() {
    let zip_lib_with = |n: usize, files: usize, body: &[u8], opts| {
        let (names, tomls) = library(n, files);
        let mut entries = Vec::new();
        let mut t = tomls.iter();
        for name in &names {
            if name.ends_with("module.toml") {
                entries.push(Entry::File(name, t.next().unwrap()));
            } else {
                entries.push(Entry::File(name, body));
            }
        }
        (zip_entries(&entries, opts), names)
    };
    let zip_lib = |n: usize, files: usize, body: &[u8]| zip_lib_with(n, files, body, stored());

    // Two courses of 1,500 files each: 3,000 in all, each under 2,000.
    let (z, _) = zip_lib(2, 1499, b"x");
    let p = read(&z);
    assert_eq!(p.bundles.len(), 2);
    assert!(p.bundles.iter().all(|b| b.files.len() == 1500));

    // On both boundaries: four courses of exactly 2,000 files each, 8,000
    // in all.
    let (z, _) = zip_lib(4, 1999, b"x");
    let p = read(&z);
    assert_eq!(p.bundles.len(), 4);
    assert!(p.bundles.iter().all(|b| b.files.len() == 2000));

    // Five courses of 1,601 files: each under 2,000, 8,005 in all.
    let (z, _) = zip_lib(5, 1600, b"x");
    let why = refused(&z);
    assert!(
        why.contains(&format!(
            "the package has more than {MAX_PACKAGE_FILES} course files"
        )),
        "{why}"
    );
    assert!(!why.contains("c0/ has more than"), "{why}");

    // Two courses of 10.5 MB each (three 3.5 MB files that don't
    // compress): 21 MB in all, past 20 MB, each under it.
    let part = noise(3_500_000, 7);
    let (z, _) = zip_lib(2, 3, &part);
    assert!(z.len() < package::MAX_PACKAGE_BYTES);
    assert_eq!(read(&z).bundles.len(), 2);

    // Five courses declaring four 4.5 MB files each: 18 MB a course, 90 MB
    // in all. Refused on the declared sizes, before anything is read (each
    // deflated file is also over the expansion ratio, reported first). The
    // 80 MB message comes only from the package-total branch, the 20 ratio
    // lines and it stay under the 50-diagnostic cap, and no course's own
    // 20 MB message appears, so this does prove the total cap.
    let (mut z, names) = zip_lib_with(5, 4, b"tiny", deflated());
    for n in names.iter().filter(|n| n.ends_with(".bin")) {
        set_size(&mut z, n, 4_500_000, false);
    }
    let why = refused(&z);
    assert!(
        why.contains("the package's course files come to more than 80 MB"),
        "{why}"
    );
    assert!(!why.contains("c0/'s course files"), "{why}");
}
