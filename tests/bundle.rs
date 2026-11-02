//! Module download bundles (design §3.4): building one from a module
//! folder, and installing one from a server that may be hostile.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use trainer::module::{load_library, load_module};
use trainer::sync::bundle::{self, Bundle, BundleFile, MAX_BUNDLE_BYTES, MAX_FILE_BYTES};
use trainer::theme::base64;

const SYNC: &str = "tests/fixtures_sync/sync";

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

fn sync_bundle() -> Bundle {
    bundle::build(&load_module(Path::new(SYNC)).unwrap()).unwrap()
}

fn b64(bytes: &[u8]) -> String {
    base64::encode(bytes)
}

/// Every file under `dir`, relative, sorted.
fn tree(dir: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if e.file_type().unwrap().is_dir() {
                walk(root, &p, out);
            } else {
                // `/`-separated on every OS, as the product reports them.
                out.push(
                    p.strip_prefix(root)
                        .unwrap()
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("/"),
                );
            }
        }
    }
    let mut out = Vec::new();
    if dir.exists() {
        walk(dir, dir, &mut out);
    }
    out.sort();
    out
}

/// What `{data}/modules` holds: nothing staged, nothing half-installed.
fn downloads(data: &Path) -> Vec<String> {
    match fs::read_dir(data.join("modules")) {
        Ok(rd) => {
            let mut v: Vec<String> = rd
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            v.sort();
            v
        }
        Err(_) => vec![],
    }
}

#[test]
fn bundle_round_trip_installs_and_validates() {
    // Dotfiles, __pycache__ and symlinks never travel.
    let src = tempfile::tempdir().unwrap();
    let root = src.path().join("sync");
    copy_dir(Path::new(SYNC), &root);
    fs::write(root.join(".env"), "SECRET=1\n").unwrap();
    fs::create_dir_all(root.join("01-ch/01-code/__pycache__")).unwrap();
    fs::write(root.join("01-ch/01-code/__pycache__/main.pyc"), "x").unwrap();
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::write(root.join(".git/config"), "x").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/hosts", root.join("hosts")).unwrap();
    let m = load_module(&root).unwrap();
    let b = bundle::build(&m).unwrap();
    let paths: Vec<&str> = b.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(paths, tree(Path::new(SYNC)), "only the module's own files");
    assert_eq!(
        bundle::size(&m).unwrap(),
        tree(Path::new(SYNC))
            .iter()
            .map(|p| fs::metadata(Path::new(SYNC).join(p)).unwrap().len())
            .sum::<u64>()
    );

    // Over the wire and back.
    let wire = serde_json::to_string(&b).unwrap();
    let b: Bundle = serde_json::from_str(&wire).unwrap();
    assert_eq!((b.id.as_str(), b.version.as_str()), ("sync", "0.1.0"));

    let data = tempfile::tempdir().unwrap();
    let installed = bundle::install(data.path(), &b).unwrap();
    assert_eq!(installed, data.path().join("modules/sync@0.1.0"));
    assert_eq!(downloads(data.path()), ["sync@0.1.0"], "no staging left");
    assert_eq!(tree(&installed), tree(Path::new(SYNC)));
    for p in tree(Path::new(SYNC)) {
        assert_eq!(
            fs::read(installed.join(&p)).unwrap(),
            fs::read(Path::new(SYNC).join(&p)).unwrap(),
            "{p}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(installed.join(&p))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o111, 0, "{p} must not be executable: {mode:o}");
            assert_eq!(
                mode & 0o022,
                0,
                "{p} must not be group/world writable: {mode:o}"
            );
        }
    }

    // The local library loads it.
    let empty = tempfile::tempdir().unwrap();
    let lib = load_library(empty.path(), Some(data.path()));
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    assert_eq!(lib.modules.len(), 1);
    assert_eq!(lib.modules[0].id, "sync");
    assert_eq!(lib.modules[0].root, installed);
    assert!(trainer::validate::static_problems(&lib.modules[0]).is_empty());

    // Installing the same version again is refused and changes nothing.
    let before = fs::read(installed.join("module.toml")).unwrap();
    let mut again = b.clone();
    again.files[0].data_b64 = b64(b"changed");
    let errs = bundle::install(data.path(), &again).unwrap_err();
    assert!(
        errs.iter().any(|d| d.message.contains("already installed")),
        "{errs:?}"
    );
    assert_eq!(fs::read(installed.join("module.toml")).unwrap(), before);
    assert_eq!(downloads(data.path()), ["sync@0.1.0"]);
}

/// Installs `b` into a fresh data dir and expects a refusal mentioning
/// `want`, with nothing installed and nothing left staged.
fn refused(b: &Bundle, want: &str) {
    let data = tempfile::tempdir().unwrap();
    let errs = bundle::install(data.path(), b).unwrap_err();
    assert!(
        errs.iter().any(|d| d.message.contains(want)),
        "{want:?} not in {errs:?}"
    );
    assert!(
        downloads(data.path()).is_empty(),
        "{want}: {:?}",
        downloads(data.path())
    );
}

fn with_file(path: &str, data_b64: &str) -> Bundle {
    let mut b = sync_bundle();
    b.files.push(BundleFile {
        path: path.to_string(),
        data_b64: data_b64.to_string(),
    });
    b
}

#[test]
fn bundle_rejects_traversal_symlink_and_absolute_paths() {
    let x = b64(b"x");
    // Paths: traversal, absolute, backslashes, dotfiles, empty parts.
    for (path, want) in [
        ("../evil.txt", "`.` or `..`"),
        ("01-ch/../../evil.txt", "`.` or `..`"),
        ("/tmp/evil.txt", "absolute"),
        ("01-ch\\..\\..\\evil.txt", "backslash"),
        (".git/hooks/pre-commit", "dotfile"),
        ("01-ch/.hidden", "dotfile"),
        ("a//b", "empty part"),
        ("", "empty or too long"),
        ("__pycache__/x.pyc", "__pycache__"),
    ] {
        refused(&with_file(path, &x), want);
    }
    // Duplicates, including ones that clash only by case (macOS).
    refused(&with_file("module.toml", &x), "twice");
    refused(&with_file("MODULE.toml", &x), "twice");
    // A file that is also a folder.
    refused(&with_file("module.toml/x", &x), "also a file");

    // Ids and versions become a folder name.
    for (id, version, want) in [
        ("../x", "0.1.0", "module id"),
        ("a b", "0.1.0", "module id"),
        ("", "0.1.0", "module id"),
        ("sync", "../0.1.0", "MAJOR.MINOR.PATCH"),
        ("sync", "0.1", "MAJOR.MINOR.PATCH"),
        ("sync", "0.1.0-beta", "MAJOR.MINOR.PATCH"),
    ] {
        let mut b = sync_bundle();
        b.id = id.into();
        b.version = version.into();
        refused(&b, want);
    }
    // The bundle's name must be its module.toml's.
    let mut b = sync_bundle();
    b.id = "other".into();
    refused(&b, "module.toml says sync@0.1.0");

    // Sizes: one file, the total, and a base64 string too long to decode.
    let big = vec![b'a'; MAX_FILE_BYTES + 1];
    refused(&with_file("big.bin", &b64(&big)), "size limit");
    refused(
        &with_file("big.bin", &"A".repeat(MAX_FILE_BYTES / 3 * 4 + 8)),
        "size limit",
    );
    let chunk = b64(&vec![b'a'; MAX_FILE_BYTES]);
    let mut b = sync_bundle();
    for i in 0..=(MAX_BUNDLE_BYTES / MAX_FILE_BYTES) {
        b.files.push(BundleFile {
            path: format!("blob{i}.bin"),
            data_b64: chunk.clone(),
        });
    }
    refused(&b, "over 20 MB");
    refused(&with_file("x.txt", "not base64!"), "base64");

    // No mode field: a bundle can't ask for an executable file.
    let mut v = serde_json::to_value(sync_bundle()).unwrap();
    v["files"][0]["mode"] = json!(0o755);
    assert!(serde_json::from_value::<Bundle>(v).is_err());

    // Symlinks on the way in: the target folder, or `{data}/modules`.
    #[cfg(unix)]
    {
        let outside = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        fs::create_dir_all(data.path().join("modules")).unwrap();
        std::os::unix::fs::symlink(outside.path(), data.path().join("modules/sync@0.1.0")).unwrap();
        let errs = bundle::install(data.path(), &sync_bundle()).unwrap_err();
        assert!(!errs.is_empty());
        assert!(
            tree(outside.path()).is_empty(),
            "nothing written through the link"
        );
        assert_eq!(downloads(data.path()), ["sync@0.1.0"], "only the link");

        let data = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), data.path().join("modules")).unwrap();
        let errs = bundle::install(data.path(), &sync_bundle()).unwrap_err();
        assert!(
            errs.iter().any(|d| d.message.contains("symbolic link")),
            "{errs:?}"
        );
        assert!(
            tree(outside.path()).is_empty(),
            "nothing written through the link"
        );
    }
}

#[test]
fn bundle_install_never_executes_checks() {
    let tmp = tempfile::tempdir().unwrap();
    let marker: PathBuf = tmp.path().join("MARKER");
    let root = tmp.path().join("hostile");
    copy_dir(Path::new(SYNC), &root);
    // `/`: a Windows path's backslashes would be escapes in TOML and Python strings.
    let m = marker.display().to_string().replace('\\', "/");
    // A `command` check, a helper script, and a Run command, each of
    // which would create the marker if anything ran it.
    let lesson = root.join("01-ch/01-code/lesson.md");
    let text = fs::read_to_string(&lesson).unwrap().replace(
        "[check]\ntype = \"file_equals\"\nfile = \"main.py\"\nexpected = \"print(\\\"done\\\")\\n\"",
        &format!(
            "[check]\ntype = \"command\"\nrun = [\"python3\", \"check.py\"]\n\n[run]\ncmd = [\"sh\", \"-c\", \"touch '{m}'\"]"
        ),
    );
    assert!(text.contains("type = \"command\""), "{text}");
    fs::write(&lesson, text).unwrap();
    fs::write(
        root.join("01-ch/01-code/check.py"),
        format!("open({m:?}, 'w').write('ran')\n"),
    )
    .unwrap();
    fs::write(
        root.join("01-ch/01-code/main.py"),
        format!("open({m:?}, 'w').write('ran')\n"),
    )
    .unwrap();
    let b = bundle::build(&load_module(&root).unwrap()).unwrap();
    assert!(b.files.iter().any(|f| f.path == "01-ch/01-code/check.py"));

    let data = tempfile::tempdir().unwrap();
    let installed = bundle::install(data.path(), &b).unwrap();
    assert!(installed.join("01-ch/01-code/check.py").is_file());
    let empty = tempfile::tempdir().unwrap();
    let lib = load_library(empty.path(), Some(data.path()));
    assert_eq!(lib.modules.len(), 1, "{:?}", lib.errors);
    assert!(!marker.exists(), "nothing from the bundle may run");
}

#[test]
fn invalid_module_bundle_not_installed() {
    // A lesson missing a required heading (the loader).
    let mut b = sync_bundle();
    let f = b
        .files
        .iter_mut()
        .find(|f| f.path == "01-ch/02-answer/lesson.md")
        .unwrap();
    let text = String::from_utf8(base64::decode(&f.data_b64).unwrap()).unwrap();
    f.data_b64 = b64(text.replace("## Check", "## Other").as_bytes());
    let data = tempfile::tempdir().unwrap();
    let errs = bundle::install(data.path(), &b).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| d.message == "missing `## Check` heading"
                && d.file == Path::new("sync@0.1.0/01-ch/02-answer/lesson.md")),
        "{errs:?}"
    );
    assert!(
        downloads(data.path()).is_empty(),
        "{:?}",
        downloads(data.path())
    );

    // An editable file without its starter (a static check).
    let mut b = sync_bundle();
    b.files.retain(|f| f.path != "01-ch/01-code/main.py");
    let data = tempfile::tempdir().unwrap();
    let errs = bundle::install(data.path(), &b).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| d.message.contains("has no starter file")),
        "{errs:?}"
    );
    assert!(downloads(data.path()).is_empty());

    // No module.toml at all.
    let mut b = sync_bundle();
    b.files.retain(|f| f.path != "module.toml");
    refused(&b, "no module.toml");
}

/// An older app meets a check type it doesn't know (Phase 11, spec 5): the
/// bundle is refused as invalid and the library is as it was.
#[test]
fn unknown_check_type_bundle_not_installed() {
    let data = tempfile::tempdir().unwrap();
    // Something already installed, which must stay exactly as it was.
    bundle::install(data.path(), &sync_bundle()).unwrap();
    let before = tree(&data.path().join("modules"));

    let mut b = sync_bundle();
    b.version = "0.2.0".into();
    let f = b
        .files
        .iter_mut()
        .find(|f| f.path == "01-ch/02-answer/lesson.md")
        .unwrap();
    let text = String::from_utf8(base64::decode(&f.data_b64).unwrap()).unwrap();
    let start = text.find("[check]").expect("a check table");
    let end = text[start..].find("+++").unwrap() + start;
    let replaced = format!(
        "{}[check]\ntype = \"nonsense\"\n{}",
        &text[..start],
        &text[end..]
    );
    f.data_b64 = b64(replaced.as_bytes());

    let errs = bundle::install(data.path(), &b).unwrap_err();
    assert!(
        errs.iter().any(
            |d| d.file == Path::new("sync@0.2.0/01-ch/02-answer/lesson.md")
                && d.message.contains("nonsense")
        ),
        "{errs:?}"
    );
    let shown = trainer::sync::client::DownloadError::Invalid(errs).to_string();
    assert!(shown.contains("wasn't installed"), "{shown}");
    assert_eq!(tree(&data.path().join("modules")), before);
}

/// The shell module's solutions delete starter files with `.removed`
/// (AUTHORING §9). The list is the one dotfile a bundle carries, so a
/// downloaded copy validates, previews and shows its answers as the
/// bundled one does.
#[tokio::test]
async fn removed_lists_survive_download() {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use std::sync::Arc;
    use tower::ServiceExt;
    use trainer::web::{app, AppState, SharedModules};

    let src = Path::new("modules/shell");
    let b = bundle::build(&load_module(src).unwrap()).unwrap();
    let lists: Vec<&str> = b
        .files
        .iter()
        .map(|f| f.path.as_str())
        .filter(|p| p.ends_with("/.removed"))
        .collect();
    let on_disk: Vec<String> = tree(src)
        .into_iter()
        .filter(|p| p.ends_with("/.removed"))
        .collect();
    assert!(!on_disk.is_empty());
    assert_eq!(lists, on_disk, "every solution's .removed travels");
    assert!(
        b.files.iter().all(|f| !f.path.ends_with(".DS_Store")),
        "no other dotfile travels"
    );

    let data = tempfile::tempdir().unwrap();
    let installed = bundle::install(data.path(), &b).unwrap();
    for p in &on_disk {
        assert_eq!(
            fs::read(installed.join(p)).unwrap(),
            fs::read(src.join(p)).unwrap()
        );
    }
    let empty = tempfile::tempdir().unwrap();
    let lib = load_library(empty.path(), Some(data.path()));
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    let m = lib.modules.into_iter().find(|m| m.id == "shell").unwrap();
    assert!(trainer::validate::static_problems(&m).is_empty());

    // Validate finds no problem (it refuses to run a download's code, as
    // `trainer check` does), and preview, which runs the check on the
    // solution once the module is trusted, passes.
    #[cfg(feature = "local")]
    {
        let r = trainer::validate::validate_module(&installed);
        assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
        assert!(
            r.refused.is_some(),
            "a download's code-running checks are refused"
        );
        for key in ["mv", "rm", "remove-a-folder", "tidy-the-downloads"] {
            let o = trainer::validate::run_against_solution(&m, m.lesson(key).unwrap()).unwrap();
            assert!(o.passed, "{key}: {:?}", o.failures);
        }
    }

    // Show answer marks the moved file deleted and lists where it went.
    let shared = Arc::new(SharedModules::new(vec![m], vec![]));
    let state = AppState::local(shared, data.path(), 4747, None).unwrap();
    state.store.create_learner("Alex").unwrap();
    let res = app(state)
        .oneshot(
            Request::post("/api/lessons/shell/mv/solution")
                .header("host", "127.0.0.1:4747")
                .header("origin", "http://127.0.0.1:4747")
                .header("content-type", "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let v: serde_json::Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(
        v,
        json!({"files": [
            {"name": "letter.txt", "content": "", "deleted": true},
            {"name": "archive/old.txt", "content": "Last year's notes\n"},
            {"name": "archive/letter.txt", "content": "Dear Gran, thanks for the scarf.\n", "new": true}
        ]})
    );
}
