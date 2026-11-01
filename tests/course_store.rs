//! Plan 2e Task 2: the course store, the on-disk layout, staged install
//! and activation, the reloadable server library and the secret store.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use trainer::accounts::SystemClock;
use trainer::courses::secrets::{Secret, SecretStore};
use trainer::courses::{layout, CourseStore, InstallPlan, Origin, Refusal, VersionState};
use trainer::module::load_module;
#[cfg(unix)]
use trainer::module::STALE_STAGING;
use trainer::sync::bundle;
use trainer::web::{LibrarySource, SharedModules};

const MINI: &str = "tests/fixtures/mini";

/// Every file under `dir` as `(relative path, bytes)`, sorted.
fn read_tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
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

/// A neutral course: the `mini` fixture under another id, version and title.
fn course(id: &str, version: &str, title: &str) -> Vec<(String, Vec<u8>)> {
    let mut files = read_tree(Path::new(MINI));
    for (path, bytes) in &mut files {
        if path == "module.toml" {
            *bytes = format!(
                "id = \"{id}\"\nversion = \"{version}\"\ntitle = \"{title}\"\nkind = \"tech\"\nsummary = \"A fixture course.\"\n"
            )
            .into_bytes();
        }
    }
    files
}

fn write_tree(root: &Path, files: &[(String, Vec<u8>)]) {
    for (path, bytes) in files {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, bytes).unwrap();
    }
}

struct Env {
    data: tempfile::TempDir,
    bundled: tempfile::TempDir,
    store: Arc<CourseStore>,
    modules: SharedModules,
}

impl Env {
    fn new() -> Self {
        let data = tempfile::tempdir().unwrap();
        let bundled = tempfile::tempdir().unwrap();
        let store = Arc::new(
            CourseStore::open(&data.path().join("progress.db"), Arc::new(SystemClock)).unwrap(),
        );
        let (modules, _) = SharedModules::library(LibrarySource::Server {
            modules_dir: Some(bundled.path().to_path_buf()),
            data_dir: data.path().to_path_buf(),
            courses: store.clone(),
        });
        Env {
            data,
            bundled,
            store,
            modules,
        }
    }

    fn courses_dir(&self) -> PathBuf {
        self.data.path().join("courses")
    }

    fn bundled_ids(&self) -> HashSet<String> {
        trainer::module::bundled_ids(Some(self.bundled.path()))
    }

    fn plan(
        &self,
        id: &str,
        version: &str,
        files: &[(String, Vec<u8>)],
        origin: &Origin,
    ) -> Result<InstallPlan, Refusal> {
        self.store
            .plan_install_files(id, version, files, origin, &self.bundled_ids())
    }

    /// Plans, stages, commits and records a version (not activated).
    fn install(&self, id: &str, version: &str, title: &str, origin: &Origin) -> InstallPlan {
        let files = course(id, version, title);
        let plan = self.plan(id, version, &files, origin).unwrap();
        if plan == InstallPlan::NoOp {
            return plan;
        }
        let staged = layout::stage(self.data.path(), id, version, &files).unwrap();
        let at = layout::commit(staged, self.data.path()).unwrap();
        assert_eq!(at, layout::version_dir(self.data.path(), id, version));
        self.store
            .record_install(
                id,
                version,
                &plan,
                origin,
                &serde_json::json!({}),
                Some("u-admin"),
            )
            .unwrap();
        plan
    }

    fn activate(&self, id: &str, version: &str) {
        self.store.activate(id, version, Some("u-admin")).unwrap();
        self.modules.reload();
    }

    /// `id -> (version, root)` of what is loaded now.
    fn loaded(&self) -> HashMap<String, (String, PathBuf)> {
        self.modules
            .snapshot()
            .modules
            .iter()
            .map(|m| (m.id.clone(), (m.version.clone(), m.root.clone())))
            .collect()
    }

    fn staging(&self) -> Vec<String> {
        match fs::read_dir(self.courses_dir()) {
            Ok(rd) => rd
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(".staging-"))
                .collect(),
            Err(_) => vec![],
        }
    }

    fn raw(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.data.path().join("progress.db")).unwrap()
    }

    fn log_len(&self) -> i64 {
        self.raw()
            .query_row("SELECT COUNT(*) FROM cm_log", [], |r| r.get(0))
            .unwrap()
    }
}

fn upload() -> Origin {
    Origin::Upload
}

fn source(id: &str) -> Origin {
    Origin::Source {
        source: id.to_string(),
        commit: "abc123".to_string(),
    }
}

// ------------------------------------------------------------ install

#[test]
fn install_then_activate_loads_course() {
    let env = Env::new();
    assert!(matches!(
        env.install("crs", "1.0.0", "Course", &upload()),
        InstallPlan::New { .. }
    ));
    env.modules.reload();
    assert!(env.loaded().is_empty(), "installed is not loaded");
    assert!(env.store.active_map().unwrap().is_empty());

    env.activate("crs", "1.0.0");
    let loaded = env.loaded();
    assert_eq!(
        loaded["crs"],
        ("1.0.0".to_string(), env.courses_dir().join("crs/1.0.0"))
    );
    assert!(
        env.modules.snapshot().load_errors.is_empty(),
        "{:?}",
        env.modules.snapshot().load_errors
    );
    let v = env.store.versions("crs").unwrap();
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].state, VersionState::Active);
    assert_eq!(v[0].origin, Origin::Upload);
    assert_eq!(v[0].installed_by.as_deref(), Some("u-admin"));
    let c = env.store.course("crs").unwrap().unwrap();
    assert_eq!(c.active_version.as_deref(), Some("1.0.0"));
    assert_eq!(c.visibility_json, r#"{"mode":"all"}"#);

    // The folders: `{data}/courses` owner-only, `<id>` 0755, files never executable.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&env.courses_dir()), 0o700);
        assert_eq!(mode(&env.courses_dir().join("crs")), 0o755);
        for (p, _) in course("crs", "1.0.0", "Course") {
            let m = mode(&env.courses_dir().join("crs/1.0.0").join(&p));
            assert_eq!(m & 0o111, 0, "{p} is executable: {m:o}");
        }
    }
}

#[test]
fn inactive_version_never_loaded() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.activate("crs", "1.0.0");
    let plan = env.install("crs", "1.1.0", "One point one", &upload());
    assert!(
        matches!(&plan, InstallPlan::Update { active: Some(a), .. } if a == "1.0.0"),
        "{plan:?}"
    );
    // A folder nothing records, as a crash between rename and row leaves.
    write_tree(
        &env.courses_dir().join("crs/9.9.9"),
        &course("crs", "9.9.9", "Stray"),
    );
    write_tree(
        &env.courses_dir().join("other/1.0.0"),
        &course("other", "1.0.0", "Stray"),
    );
    env.modules.reload();
    let loaded = env.loaded();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded["crs"].0, "1.0.0");
    assert_eq!(env.modules.snapshot().modules[0].title, "One");
    let states: Vec<(String, VersionState)> = env
        .store
        .versions("crs")
        .unwrap()
        .into_iter()
        .map(|v| (v.version, v.state))
        .collect();
    assert_eq!(
        states,
        [
            ("1.1.0".to_string(), VersionState::Ready),
            ("1.0.0".to_string(), VersionState::Active)
        ]
    );
}

#[test]
fn activate_older_version_rolls_back() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.activate("crs", "1.0.0");
    env.install("crs", "2.0.0", "Two", &upload());
    env.activate("crs", "2.0.0");
    assert_eq!(env.loaded()["crs"].0, "2.0.0");
    env.activate("crs", "1.0.0");
    assert_eq!(env.loaded()["crs"].0, "1.0.0");
    assert_eq!(env.modules.snapshot().modules[0].title, "One");
    let states: Vec<VersionState> = env
        .store
        .versions("crs")
        .unwrap()
        .into_iter()
        .map(|v| v.state)
        .collect();
    assert_eq!(states, [VersionState::Superseded, VersionState::Active]);
    // Both versions stay on disk.
    assert!(env.courses_dir().join("crs/2.0.0/module.toml").is_file());

    // Unknown courses and versions are 404s.
    assert_eq!(
        env.store
            .activate("crs", "3.0.0", None)
            .unwrap_err()
            .status(),
        404
    );
    assert_eq!(
        env.store
            .activate("nope", "1.0.0", None)
            .unwrap_err()
            .status(),
        404
    );
    assert_eq!(env.loaded()["crs"].0, "1.0.0");
}

#[cfg(unix)]
fn set_mtime(p: &Path, age: std::time::Duration) {
    fs::File::open(p)
        .unwrap()
        .set_modified(std::time::SystemTime::now() - age)
        .unwrap();
}

/// A crash after unpacking leaves a staging folder; one after the rename
/// leaves a version folder with no row. Neither changes the library, and
/// the staging folder is swept once it is stale.
#[cfg(unix)]
#[test]
fn install_is_atomic_on_interrupt() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.activate("crs", "1.0.0");
    let before = env.loaded();

    // Interrupted after unpack: the process dies with the folder staged.
    let files = course("crs", "1.1.0", "One point one");
    let staged = layout::stage(env.data.path(), "crs", "1.1.0", &files).unwrap();
    let held = staged.path().to_path_buf();
    std::mem::forget(staged);
    // A live process holds its staging folders by name, and a forgotten
    // `Staged` still holds its own; renamed, it stands for one a process
    // that has gone left behind.
    let left = held.with_file_name(".staging-00000000-0000-0000-0000-00000000dead");
    std::fs::rename(&held, &left).unwrap();
    env.modules.reload();
    assert_eq!(env.loaded(), before);
    assert_eq!(env.staging().len(), 1);

    // Interrupted after the rename, before the row.
    let files = course("crs", "1.2.0", "One point two");
    let plan = env.plan("crs", "1.2.0", &files, &upload()).unwrap();
    assert!(matches!(plan, InstallPlan::Update { .. }));
    let staged = layout::stage(env.data.path(), "crs", "1.2.0", &files).unwrap();
    layout::commit(staged, env.data.path()).unwrap();
    env.modules.reload();
    assert_eq!(env.loaded(), before, "a folder with no row is never loaded");
    assert_eq!(env.store.versions("crs").unwrap().len(), 1);

    // A fresh staging folder is an install in progress: kept.
    env.modules.reload();
    assert!(left.exists());
    // Stale: swept on the next load.
    set_mtime(&left, STALE_STAGING + std::time::Duration::from_secs(60));
    env.modules.reload();
    assert!(!left.exists(), "stale staging is swept");
    assert!(env.staging().is_empty());
    assert_eq!(env.loaded(), before);
}

#[test]
fn staged_folder_never_loaded_and_dropped_on_failure() {
    let env = Env::new();
    let files = course("crs", "1.0.0", "One");
    let staged = layout::stage(env.data.path(), "crs", "1.0.0", &files).unwrap();
    assert!(staged.path().join("module.toml").is_file());
    assert_eq!(staged.module().id, "crs");
    // Even with a row pointing at the id, the staging folder isn't loaded.
    let mut active = HashMap::new();
    active.insert("crs".to_string(), "1.0.0".to_string());
    let lib = trainer::module::load_installed(&env.courses_dir(), &active);
    assert!(lib.modules.is_empty());
    assert_eq!(lib.errors.len(), 1, "{:?}", lib.errors);
    let path = staged.path().to_path_buf();
    drop(staged);
    assert!(!path.exists(), "dropping a Staged removes its folder");

    // A course that fails its static checks leaves nothing staged.
    let mut broken = course("crs", "1.0.0", "One");
    // An editable file with no starter.
    broken.retain(|(p, _)| p != "01-basics/02-file/notes.txt");
    let errs = layout::stage(env.data.path(), "crs", "1.0.0", &broken).unwrap_err();
    assert!(!errs.is_empty());
    assert!(
        errs.iter().all(|d| d.file.starts_with("crs@1.0.0")),
        "named inside the course: {errs:?}"
    );
    assert!(env.staging().is_empty());

    // A hostile path is refused before anything is written.
    let mut hostile = course("crs", "1.0.0", "One");
    hostile.push(("../escape.txt".to_string(), b"x".to_vec()));
    assert!(layout::stage(env.data.path(), "crs", "1.0.0", &hostile).is_err());
    assert!(!env.data.path().join("escape.txt").exists());
    // The id and version in module.toml must match.
    let errs = layout::stage(env.data.path(), "crs", "2.0.0", &files).unwrap_err();
    assert!(
        errs[0].message.contains("module.toml says crs@1.0.0"),
        "{errs:?}"
    );
    assert!(env.staging().is_empty());

    // A version already in place is never overwritten; the staging goes.
    env.install("crs", "1.0.0", "One", &upload());
    let staged = layout::stage(
        env.data.path(),
        "crs",
        "1.0.0",
        &course("crs", "1.0.0", "Changed"),
    )
    .unwrap();
    let errs = layout::commit(staged, env.data.path()).unwrap_err();
    assert!(errs[0].message.contains("already installed"), "{errs:?}");
    assert!(env.staging().is_empty());
    let toml = fs::read_to_string(env.courses_dir().join("crs/1.0.0/module.toml")).unwrap();
    assert!(toml.contains("title = \"One\""));
}

// ------------------------------------------------------- version rules

#[test]
fn bundled_id_import_refused() {
    let env = Env::new();
    write_tree(
        &env.bundled.path().join("crs"),
        &course("crs", "1.0.0", "Bundled"),
    );
    env.modules.reload();
    let files = course("crs", "2.0.0", "Import");
    let e = env.plan("crs", "2.0.0", &files, &upload()).unwrap_err();
    assert_eq!(e.status(), 409);
    assert!(e.to_string().contains("--modules folder"), "{e}");

    // The same rule through a wire bundle.
    let src = tempfile::tempdir().unwrap();
    write_tree(src.path(), &files);
    let b = bundle::build(&load_module(src.path()).unwrap()).unwrap();
    let e = env
        .store
        .plan_install(&b, &source("s1"), &env.bundled_ids())
        .unwrap_err();
    assert!(e.to_string().contains("--modules folder"), "{e}");
}

#[test]
fn same_version_changed_content_refused() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    let e = env
        .plan(
            "crs",
            "1.0.0",
            &course("crs", "1.0.0", "Changed"),
            &upload(),
        )
        .unwrap_err();
    assert_eq!(e.status(), 409);
    assert!(e.to_string().contains("bump the version"), "{e}");
}

#[test]
fn same_version_same_digest_is_noop() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    let files = course("crs", "1.0.0", "One");
    assert_eq!(
        env.plan("crs", "1.0.0", &files, &upload()).unwrap(),
        InstallPlan::NoOp
    );
    // The wire bundle digests the same as the decoded files.
    let src = tempfile::tempdir().unwrap();
    write_tree(src.path(), &files);
    let b = bundle::build(&load_module(src.path()).unwrap()).unwrap();
    assert_eq!(
        env.store
            .plan_install(&b, &upload(), &HashSet::new())
            .unwrap(),
        InstallPlan::NoOp
    );
    // The digest frames each file: moving bytes between a path and its
    // content changes it.
    let a = trainer::courses::digest([("ab", &b"c"[..])]);
    let b = trainer::courses::digest([("a", &b"bc"[..])]);
    assert_ne!(a, b);
    assert_eq!(a.len(), 64);
    // Order doesn't matter: files are sorted by path.
    assert_eq!(
        trainer::courses::digest([("x", &b"1"[..]), ("y", &b"2"[..])]),
        trainer::courses::digest([("y", &b"2"[..]), ("x", &b"1"[..])])
    );
}

#[test]
fn older_version_refused() {
    let env = Env::new();
    env.install("crs", "1.2.0", "One", &upload());
    env.activate("crs", "1.2.0");
    for older in ["1.1.9", "0.9.0", "1.0.10"] {
        let e = env
            .plan("crs", older, &course("crs", older, "Old"), &upload())
            .unwrap_err();
        assert_eq!(e.status(), 409, "{older}");
        assert!(e.to_string().contains("Roll back"), "{e}");
    }
    // Numeric, not textual: 1.10.0 is higher than 1.2.0.
    assert!(matches!(
        env.plan("crs", "1.10.0", &course("crs", "1.10.0", "New"), &upload())
            .unwrap(),
        InstallPlan::Update { .. }
    ));
    // Not MAJOR.MINOR.PATCH.
    for bad in ["1.3", "1.3.0-beta", "01.3.0"] {
        let e = env
            .plan("crs", bad, &course("crs", bad, "Bad"), &upload())
            .unwrap_err();
        assert_eq!(e.status(), 422, "{bad}");
    }
}

#[test]
fn other_source_id_refused() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &source("s1"));
    // An upload, or another source, can't take an id a source holds.
    for origin in [upload(), source("s2")] {
        let e = env
            .plan("crs", "2.0.0", &course("crs", "2.0.0", "Two"), &origin)
            .unwrap_err();
        assert_eq!(e.status(), 409);
        assert!(e.to_string().contains("remove it first"), "{e}");
    }
    // The same source updates it.
    assert!(matches!(
        env.plan(
            "crs",
            "2.0.0",
            &course("crs", "2.0.0", "Two"),
            &source("s1")
        )
        .unwrap(),
        InstallPlan::Update { .. }
    ));
    // A removed course from another source still holds its id (E30).
    env.raw()
        .execute(
            "UPDATE cm_courses SET state = 'removed' WHERE id = 'crs'",
            [],
        )
        .unwrap();
    let e = env
        .plan(
            "crs",
            "2.0.0",
            &course("crs", "2.0.0", "Two"),
            &source("s2"),
        )
        .unwrap_err();
    assert_eq!(e.status(), 409);
    assert!(e.to_string().contains("removed course crs"), "{e}");
    assert!(e.to_string().contains("s1"), "{e}");
}

// ------------------------------------------------------------ library

#[test]
fn image_bundled_id_over_import_reported() {
    let env = Env::new();
    env.install("crs", "1.0.0", "Imported", &upload());
    env.activate("crs", "1.0.0");
    assert_eq!(env.loaded()["crs"].1, env.courses_dir().join("crs/1.0.0"));

    // A new image bundles that id: the bundled one loads.
    write_tree(
        &env.bundled.path().join("crs"),
        &course("crs", "0.5.0", "Bundled"),
    );
    env.modules.reload();
    let set = env.modules.snapshot();
    assert_eq!(set.modules.len(), 1);
    assert_eq!(set.modules[0].title, "Bundled");
    assert_eq!(set.modules[0].root, env.bundled.path().join("crs"));
    assert_eq!(set.load_errors.len(), 1, "{:?}", set.load_errors);
    let e = &set.load_errors[0];
    assert!(
        e.file.starts_with(env.courses_dir().join("crs/1.0.0")),
        "{e}"
    );
    assert!(e.message.contains("imported course `crs`"), "{e}");

    // Two bundled folders with the id: neither loads, nor does the import.
    write_tree(
        &env.bundled.path().join("crs-copy"),
        &course("crs", "0.5.0", "Bundled"),
    );
    env.modules.reload();
    let set = env.modules.snapshot();
    assert!(
        set.modules.is_empty(),
        "{:?}",
        set.modules.iter().map(|m| &m.root).collect::<Vec<_>>()
    );
    assert!(set
        .load_errors
        .iter()
        .any(|d| d.message.contains("duplicate module id")));
    assert!(set
        .load_errors
        .iter()
        .any(|d| d.message.contains("imported course `crs`")));
}

#[test]
fn reload_never_changes_a_request_midway() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.activate("crs", "1.0.0");
    env.install("crs", "1.1.0", "Two", &upload());
    let request = env.modules.snapshot();
    env.activate("crs", "1.1.0");
    assert_eq!(
        request.modules[0].version, "1.0.0",
        "the request's snapshot"
    );
    assert_eq!(request.modules[0].title, "One");
    assert_eq!(env.modules.snapshot().modules[0].version, "1.1.0");
}

#[tokio::test]
async fn reload_runs_off_the_async_workers() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.store.activate("crs", "1.0.0", None).unwrap();
    let Env { modules, data, .. } = env;
    let modules = Arc::new(modules);
    modules.reload_off_workers().await.unwrap();
    assert_eq!(modules.snapshot().modules[0].id, "crs");
    drop(data);
}

#[test]
fn local_download_install_unchanged() {
    // The local app's install still stages under `{data}/modules` and
    // renames into `<id>@<version>`; nothing goes near `{data}/courses`.
    let data = tempfile::tempdir().unwrap();
    let src = tempfile::tempdir().unwrap();
    write_tree(src.path(), &course("crs", "1.0.0", "One"));
    let b = bundle::build(&load_module(src.path()).unwrap()).unwrap();
    let at = bundle::install(data.path(), &b).unwrap();
    assert_eq!(at, data.path().join("modules/crs@1.0.0"));
    assert!(!data.path().join("courses").exists());
    let names: Vec<String> = fs::read_dir(data.path().join("modules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["crs@1.0.0"], "no staging left");
    let errs = bundle::install(data.path(), &b).unwrap_err();
    assert!(
        errs[0].message.contains("crs@1.0.0 is already installed"),
        "{errs:?}"
    );
    // A failing bundle names its files as before, inside `<id>@<version>`.
    let mut bad = b.clone();
    bad.files
        .retain(|f| f.path != "01-basics/02-file/notes.txt");
    let elsewhere = tempfile::tempdir().unwrap();
    let errs = bundle::install(elsewhere.path(), &bad).unwrap_err();
    assert!(
        errs.iter()
            .any(|d| d.file == Path::new("crs@1.0.0/01-basics/02-file/lesson.md")),
        "{errs:?}"
    );
    let empty = tempfile::tempdir().unwrap();
    let lib = trainer::module::load_library(empty.path(), Some(data.path()));
    assert_eq!(lib.modules.len(), 1);
    assert_eq!(lib.modules[0].version, "1.0.0");
}

// --------------------------------------------------------- CLI refusal

/// A course `mk` whose `01-code` check writes `marker` when it runs.
#[cfg(feature = "local")]
fn marker_course(root: &Path, marker: &Path) {
    let code = root.join("01-a/01-code");
    fs::create_dir_all(&code).unwrap();
    fs::create_dir_all(root.join("solutions/01-a/01-code")).unwrap();
    fs::write(
        root.join("module.toml"),
        "id = \"mk\"\nversion = \"1.0.0\"\ntitle = \"Mk\"\nkind = \"tech\"\nsummary = \"s\"\n",
    )
    .unwrap();
    fs::write(root.join("01-a/_chapter.md"), "# A\n").unwrap();
    fs::write(
        code.join("lesson.md"),
        format!(
            "+++\nkey = \"code\"\nwork_area = \"terminal\"\n\n[check]\ntype = \"command\"\nrun = [\"sh\", \"-c\", \"echo ran >> '{}'; test -f ok.txt\"]\n+++\n# X\n\n## Concept\n\nC.\n\n## Example\n\nE.\n\n## Try it\n\nDo it.\n\n## Check\n\nok.\n",
            marker.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    fs::write(root.join("solutions/01-a/01-code/ok.txt"), "x\n").unwrap();
}

#[cfg(feature = "local")]
#[test]
fn cli_refuses_imported_course_code() {
    let data = tempfile::tempdir().unwrap();
    let marker = data.path().join("marker");
    let imported = data.path().join("courses/mk/1.0.0");
    marker_course(&imported, &marker);
    let trainer = env!("CARGO_BIN_EXE_trainer");

    let out = std::process::Command::new(trainer)
        .arg("validate")
        .arg(&imported)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("course imported into a server"), "{stderr}");
    assert!(!marker.exists(), "validate ran an imported course's check");

    let work = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(trainer)
        .arg("check")
        .arg(&imported)
        .args(["code", "--work"])
        .arg(work.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("course imported into a server"), "{stderr}");
    assert!(!marker.exists(), "check ran an imported course's check");
    assert!(!data.path().join("progress.db").exists());

    // The same course in an author's folder runs as before.
    let author = tempfile::tempdir().unwrap();
    marker_course(&author.path().join("mk"), &marker);
    let r = trainer::validate::validate_module(&author.path().join("mk"));
    assert!(r.refused.is_none(), "{:?}", r.refused);
    assert!(marker.exists());
}

/// I1: a version folder start-up moved aside (`courses/.orphan-*`) is
/// refused by the CLI like any imported course.
#[cfg(feature = "local")]
#[test]
fn cli_refuses_an_orphaned_course_folder() {
    let data = tempfile::tempdir().unwrap();
    let marker = data.path().join("marker");
    let orphan = data.path().join("courses/.orphan-1700000000-mk-1.0.0");
    marker_course(&orphan, &marker);
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .arg("validate")
        .arg(&orphan)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("course imported into a server"), "{stderr}");
    assert!(!marker.exists(), "validate ran an orphaned course's check");
}

// ----------------------------------------------------------- the log

#[test]
fn cm_log_is_append_only() {
    // No statement in src/courses updates or deletes a log row.
    let re = regex::Regex::new(
        r"(?i)\b(update|delete\s+from|replace\s+into|insert\s+or\s+replace\s+into)\s+cm_log\b",
    )
    .unwrap();
    for e in fs::read_dir("src/courses").unwrap() {
        let p = e.unwrap().path();
        let src = fs::read_to_string(&p).unwrap();
        assert!(!re.is_match(&src), "{} changes cm_log rows", p.display());
    }

    let env = Env::new();
    let mut len = env.log_len();
    let mut grew = |env: &Env, what: &str| {
        let n = env.log_len();
        assert!(n > len, "{what}: the log grew ({len} -> {n})");
        len = n;
    };
    env.install("crs", "1.0.0", "One", &upload());
    grew(&env, "install");
    env.activate("crs", "1.0.0");
    grew(&env, "activate");
    env.activate("crs", "1.0.0");
    grew(&env, "activate again");
    env.store
        .append_log(&trainer::courses::LogEntry {
            actor: None,
            action: "job_started",
            course_id: None,
            source_id: None,
            outcome: "started",
            data: serde_json::json!({}),
        })
        .unwrap();
    grew(&env, "a scheduler row");
    let rows = env.store.log("crs", 50).unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| (r.action.as_str(), r.outcome.as_str()))
            .collect::<Vec<_>>(),
        [
            ("activate", "unchanged"),
            ("activate", "ok"),
            ("install", "ready")
        ]
    );
    assert!(rows
        .iter()
        .all(|r| r.actor_user_id.as_deref() == Some("u-admin")));

    // The database refuses edits, from any connection.
    let raw = env.raw();
    assert!(raw.execute("UPDATE cm_log SET at = 0", []).is_err());
    assert!(raw.execute("DELETE FROM cm_log", []).is_err());
    assert_eq!(env.log_len(), len);
}

#[test]
fn schema_is_additive() {
    // Only CREATE TABLE / INDEX / TRIGGER IF NOT EXISTS cm_*, and no ALTER.
    let stmt = regex::Regex::new(r"(?s)CREATE (TABLE|INDEX|TRIGGER) IF NOT EXISTS (\w+)").unwrap();
    let schema = trainer::courses::SCHEMA;
    let names: Vec<&str> = stmt
        .captures_iter(schema)
        .map(|c| c.get(2).unwrap().as_str())
        .collect();
    assert!(names.len() >= 6, "{names:?}");
    assert!(names.iter().all(|n| n.starts_with("cm_")), "{names:?}");
    assert_eq!(
        schema.matches("CREATE ").count(),
        names.len(),
        "every CREATE is IF NOT EXISTS cm_*"
    );
    for word in ["ALTER", "DROP", "INSERT"] {
        assert!(
            !schema.to_uppercase().contains(word),
            "{word} in the schema"
        );
    }
    // UPDATE and DELETE appear only as the triggers' events.
    assert_eq!(schema.matches("UPDATE").count(), 1);
    assert_eq!(schema.matches("BEFORE UPDATE ON cm_log").count(), 1);
    assert_eq!(schema.matches("DELETE").count(), 1);
    assert_eq!(schema.matches("BEFORE DELETE ON cm_log").count(), 1);
    for e in fs::read_dir("src/courses").unwrap() {
        let p = e.unwrap().path();
        let src = fs::read_to_string(&p).unwrap();
        assert!(!src.contains("ALTER TABLE"), "{}", p.display());
    }

    // Against a database the other stores made: their objects unchanged,
    // and everything new is cm_*.
    let data = tempfile::tempdir().unwrap();
    let db = data.path().join("progress.db");
    let config = trainer::server::ServerConfig::load(data.path(), Default::default()).unwrap();
    drop(trainer::server::ServerState::open(config, Default::default()).unwrap());
    drop(trainer::progress::ProgressStore::open_server(&db).unwrap());
    let objects = || -> Vec<(String, Option<String>)> {
        let c = rusqlite::Connection::open(&db).unwrap();
        let mut s = c
            .prepare("SELECT name, sql FROM sqlite_master ORDER BY name")
            .unwrap();
        s.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    };
    let before = objects();
    drop(CourseStore::open(&db, Arc::new(SystemClock)).unwrap());
    let after = objects();
    for o in &before {
        assert!(after.contains(o), "{} changed", o.0);
    }
    let added: Vec<&String> = after
        .iter()
        .filter(|o| !before.contains(o))
        .map(|o| &o.0)
        .collect();
    assert!(!added.is_empty());
    assert!(
        added
            .iter()
            .all(|n| n.starts_with("cm_") || n.starts_with("sqlite_autoindex_cm_")),
        "{added:?}"
    );
    // Opening twice is fine.
    drop(CourseStore::open(&db, Arc::new(SystemClock)).unwrap());
    assert_eq!(objects(), after);
}

// ------------------------------------------------------------ secrets

#[cfg(unix)]
#[test]
fn secrets_dir_world_readable_refuses_start() {
    use std::os::unix::fs::PermissionsExt;
    let chmod = |p: &Path, m: u32| fs::set_permissions(p, fs::Permissions::from_mode(m)).unwrap();

    let data = tempfile::tempdir().unwrap();
    let store = SecretStore::open(data.path()).unwrap();
    let dir = data.path().join("secrets");
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    store
        .set("token-a", &Secret::new("s3cr3t-value"), None)
        .unwrap();

    chmod(&dir, 0o755);
    let e = SecretStore::open(data.path()).unwrap_err();
    assert!(format!("{e:#}").contains("open to other users"), "{e:#}");
    chmod(&dir, 0o700);
    chmod(&dir.join("token-a"), 0o644);
    let e = SecretStore::open(data.path()).unwrap_err();
    assert!(format!("{e:#}").contains("token-a"), "{e:#}");
    assert!(!format!("{e:#}").contains("s3cr3t-value"));
    // Read at use: a loosened file is an error, never a value.
    assert!(store.get("token-a").is_err());

    // `serve` won't start, and never says it is listening.
    let modules = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
        .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
        .arg(data.path())
        .arg("--modules")
        .arg(modules.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stdout}{stderr}");
    assert!(!stdout.contains("listening"), "{stdout}");
    assert!(stderr.contains("secrets"), "{stderr}");
    assert!(!stderr.contains("s3cr3t-value") && !stdout.contains("s3cr3t-value"));
}

#[test]
fn secret_debug_and_display_are_redacted() {
    let s = Secret::new("ghp_planted_token_value");
    assert_eq!(format!("{s}"), "[secret]");
    assert_eq!(format!("{s:?}"), "[secret]");
    assert_eq!(format!("{:?}", Some(s.clone())), "Some([secret])");
    assert_eq!(s.expose(), "ghp_planted_token_value");

    let data = tempfile::tempdir().unwrap();
    let store = SecretStore::open(data.path()).unwrap();
    // Errors name the secret, never its value.
    let e = store.set("../escape", &s, None).unwrap_err();
    assert!(!format!("{e:#}").contains("ghp_planted"), "{e:#}");
    assert!(!data.path().join("escape").exists());
    store.set("source-1", &s, Some("u-admin")).unwrap();
    let got = store.get("source-1").unwrap();
    assert_eq!(format!("{got:?}"), "Some([secret])");
    assert!(!format!("{store:?}").contains("ghp_planted"));
}

#[test]
fn secret_set_is_read_at_next_use() {
    let data = tempfile::tempdir().unwrap();
    let server = SecretStore::open(data.path()).unwrap();
    assert!(server.get("update-check-push-url").unwrap().is_none());
    assert!(server.meta("update-check-push-url").unwrap().is_none());

    // `trainer secret set`, another process, another store.
    let cli = SecretStore::open(data.path()).unwrap();
    cli.set("update-check-push-url", &Secret::new("http://one"), None)
        .unwrap();
    assert_eq!(
        server
            .get("update-check-push-url")
            .unwrap()
            .unwrap()
            .expose(),
        "http://one",
        "seen without a restart"
    );
    cli.set(
        "update-check-push-url",
        &Secret::new("http://two"),
        Some("u-admin"),
    )
    .unwrap();
    assert_eq!(
        server
            .get("update-check-push-url")
            .unwrap()
            .unwrap()
            .expose(),
        "http://two"
    );
    let meta = server.meta("update-check-push-url").unwrap().unwrap();
    assert_eq!(meta.set_by.as_deref(), Some("u-admin"));
    assert!(meta.set_at > 0);

    // Written 0600 by temp-then-rename: no temporary file is left.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for e in fs::read_dir(data.path().join("secrets")).unwrap() {
            let e = e.unwrap();
            let name = e.file_name().to_string_lossy().into_owned();
            assert!(!name.starts_with(".tmp-"), "{name}");
            assert_eq!(
                e.metadata().unwrap().permissions().mode() & 0o777,
                0o600,
                "{name}"
            );
        }
    }
    cli.clear("update-check-push-url").unwrap();
    assert!(server.get("update-check-push-url").unwrap().is_none());
    assert!(server.meta("update-check-push-url").unwrap().is_none());
    cli.clear("update-check-push-url").unwrap();
}

// ------------------------------------------------------- fix round 1

/// Runs `trainer validate` and `trainer check` on `dir` and expects both
/// to refuse the code-running check (exit 2) without running it.
#[cfg(feature = "local")]
fn cli_refuses(dir: &Path, marker: &Path, why: &str) {
    let trainer = env!("CARGO_BIN_EXE_trainer");
    let out = std::process::Command::new(trainer)
        .arg("validate")
        .arg(dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(2),
        "validate {}: {stderr}",
        dir.display()
    );
    assert!(stderr.contains(why), "{stderr}");
    let work = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(trainer)
        .arg("check")
        .arg(dir)
        .args(["code", "--work"])
        .arg(work.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        out.status.code(),
        Some(2),
        "check {}: {stderr}",
        dir.display()
    );
    assert!(!marker.exists(), "{} ran natively", dir.display());
}

/// M1: a linked `{data}/courses` or id folder hides nothing from the CLI,
/// loads nothing on the server, and stops `serve`.
#[cfg(unix)]
#[test]
fn imported_course_behind_a_link_never_runs_or_loads() {
    let store = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let marker = store.path().join("marker");
    #[cfg(feature = "local")]
    marker_course(&store.path().join("mk/1.0.0"), &marker);
    #[cfg(not(feature = "local"))]
    write_tree(&store.path().join("mk/1.0.0"), &course("mk", "1.0.0", "Mk"));
    std::os::unix::fs::symlink(store.path(), data.path().join("courses")).unwrap();
    #[cfg(feature = "local")]
    {
        cli_refuses(
            &data.path().join("courses/mk/1.0.0"),
            &marker,
            "course imported into a server",
        );
        // A linked id folder, under a real `courses`.
        let other = tempfile::tempdir().unwrap();
        fs::create_dir_all(other.path().join("courses")).unwrap();
        std::os::unix::fs::symlink(store.path().join("mk"), other.path().join("courses/mk"))
            .unwrap();
        cli_refuses(
            &other.path().join("courses/mk/1.0.0"),
            &marker,
            "course imported into a server",
        );
        // A case variant of `courses`.
        let upper = tempfile::tempdir().unwrap();
        marker_course(&upper.path().join("Courses/mk/1.0.0"), &marker);
        cli_refuses(
            &upper.path().join("Courses/mk/1.0.0"),
            &marker,
            "course imported into a server",
        );
    }

    // The server loads nothing through the link.
    let mut active = HashMap::new();
    active.insert("mk".to_string(), "1.0.0".to_string());
    let lib = trainer::module::load_installed(&data.path().join("courses"), &active);
    assert!(lib.modules.is_empty());
    assert_eq!(lib.errors.len(), 1, "{:?}", lib.errors);
    assert!(
        lib.errors[0].message.contains("symbolic link"),
        "{:?}",
        lib.errors
    );

    // And won't start.
    let refused = |data: &Path| {
        let modules = tempfile::tempdir().unwrap();
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_trainer"))
            .args(["serve", "--bind", "127.0.0.1:0", "--data-dir"])
            .arg(data)
            .arg("--modules")
            .arg(modules.path())
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{stdout}{stderr}");
        assert!(!stdout.contains("listening"), "{stdout}");
        assert!(stderr.contains("symbolic link"), "{stderr}");
    };
    refused(data.path());
    // A linked version folder under real folders.
    let d2 = tempfile::tempdir().unwrap();
    fs::create_dir_all(d2.path().join("courses/mk")).unwrap();
    std::os::unix::fs::symlink(
        store.path().join("mk/1.0.0"),
        d2.path().join("courses/mk/1.0.0"),
    )
    .unwrap();
    refused(d2.path());
    assert!(!marker.exists());
}

/// M2: a staging folder holds unvetted code; the CLI never runs it.
#[cfg(feature = "local")]
#[test]
fn staging_folder_code_never_runs_from_the_cli() {
    let data = tempfile::tempdir().unwrap();
    let marker = data.path().join("marker");
    let course_staging = data.path().join("courses/.staging-0000");
    marker_course(&course_staging, &marker);
    cli_refuses(&course_staging, &marker, "course imported into a server");
    let download_staging = data.path().join("modules/.staging-0001");
    marker_course(&download_staging, &marker);
    cli_refuses(&download_staging, &marker, "was downloaded from a server");
}

/// M3: reloads run one at a time, so a reload that read the store before
/// an activate can't swap its older set in after the activate's reload.
#[test]
fn concurrent_reloads_never_leave_a_stale_set() {
    use std::sync::mpsc;
    use std::time::Duration;
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.install("crs", "1.1.0", "Two", &upload());
    env.activate("crs", "1.0.0");
    let env = Arc::new(env);

    // A: loads 1.0.0, then holds its swap until released (or 2 s).
    let (loaded_tx, loaded_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let a = {
        let env = env.clone();
        std::thread::spawn(move || {
            env.modules.reload_pausing_before_swap(|| {
                loaded_tx.send(()).unwrap();
                let _ = release_rx.recv_timeout(Duration::from_secs(2));
            })
        })
    };
    loaded_rx.recv().unwrap();
    // B: the activate's reload, started while A holds its old load.
    env.store.activate("crs", "1.1.0", None).unwrap();
    let b = {
        let env = env.clone();
        std::thread::spawn(move || env.modules.reload())
    };
    // Unserialised, B would swap 1.1.0 in now and A's 1.0.0 after it.
    std::thread::sleep(Duration::from_millis(200));
    release_tx.send(()).unwrap();
    a.join().unwrap();
    b.join().unwrap();
    assert_eq!(env.loaded()["crs"].0, "1.1.0", "the newest state wins");
}

/// M4: a bundled folder that fails to load still reserves its id, and so
/// does a duplicated one, for the rules and for the library.
#[test]
fn broken_bundled_folder_still_reserves_its_id() {
    let env = Env::new();
    env.install("crs", "1.0.0", "Imported", &upload());
    env.install("dup", "1.0.0", "Imported", &upload());
    env.activate("crs", "1.0.0");
    env.activate("dup", "1.0.0");
    // A bundled `crs` whose lesson is broken, and two bundled `dup`s.
    let mut broken = course("crs", "0.5.0", "Bundled");
    for (p, b) in &mut broken {
        if p.ends_with("01-hello/lesson.md") {
            *b = b"+++\nwork_area = \"nope\"\n+++\n# X\n".to_vec();
        }
    }
    write_tree(&env.bundled.path().join("crs"), &broken);
    write_tree(
        &env.bundled.path().join("dup-a"),
        &course("dup", "0.5.0", "A"),
    );
    write_tree(
        &env.bundled.path().join("dup-b"),
        &course("dup", "0.5.0", "B"),
    );
    // Only module.toml unreadable: the folder name is the claim.
    fs::create_dir_all(env.bundled.path().join("bare")).unwrap();
    env.modules.reload();
    let set = env.modules.snapshot();
    assert!(
        set.modules.is_empty(),
        "{:?}",
        set.modules.iter().map(|m| &m.root).collect::<Vec<_>>()
    );
    for id in ["crs", "dup"] {
        assert!(
            set.load_errors
                .iter()
                .any(|d| d.message.contains(&format!("imported course `{id}`"))),
            "{id}: {:?}",
            set.load_errors
        );
    }
    let ids = trainer::module::bundled_ids(Some(env.bundled.path()));
    for id in ["crs", "dup", "bare"] {
        assert!(ids.contains(id), "{id}: {ids:?}");
    }
    let e = env
        .plan("bare", "1.0.0", &course("bare", "1.0.0", "X"), &upload())
        .unwrap_err();
    assert!(e.to_string().contains("--modules folder"), "{e}");
}

/// M6: activate refuses a removed course and a version whose folder is gone.
#[test]
fn activate_refuses_removed_course_and_missing_folder() {
    let env = Env::new();
    env.install("crs", "1.0.0", "One", &upload());
    env.install("crs", "1.1.0", "Two", &upload());
    env.activate("crs", "1.0.0");
    fs::remove_dir_all(env.courses_dir().join("crs/1.1.0")).unwrap();
    let e = env.store.activate("crs", "1.1.0", None).unwrap_err();
    assert_eq!(e.status(), 409);
    assert!(e.to_string().contains("folder is missing"), "{e}");
    env.raw()
        .execute(
            "UPDATE cm_courses SET state = 'removed' WHERE id = 'crs'",
            [],
        )
        .unwrap();
    let e = env.store.activate("crs", "1.0.0", None).unwrap_err();
    assert_eq!(e.status(), 409);
    assert!(e.to_string().contains("removed"), "{e}");
    assert_eq!(
        env.store
            .course("crs")
            .unwrap()
            .unwrap()
            .active_version
            .as_deref(),
        Some("1.0.0")
    );
}

/// M5 and M7: a hand-set secret loses one trailing newline; `set_at` is
/// the injected clock's; caps come before hashing; a bad log row is an
/// error, never null.
#[test]
fn small_store_and_secret_rules() {
    let data = tempfile::tempdir().unwrap();
    let start = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000);
    let secrets = SecretStore::open(data.path())
        .unwrap()
        .with_clock(Arc::new(trainer::accounts::ManualClock::new(start)));
    secrets.set("a", &Secret::new("v"), None).unwrap();
    assert_eq!(secrets.meta("a").unwrap().unwrap().set_at, 1_000_000);
    for (written, read) in [
        ("tok\n", "tok"),
        ("tok\r\n", "tok"),
        ("tok\n\n", "tok\n"),
        ("tok", "tok"),
    ] {
        let p = data.path().join("secrets/hand");
        fs::write(&p, written).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert_eq!(
            secrets.get("hand").unwrap().unwrap().expose(),
            read,
            "{written:?}"
        );
    }

    let env = Env::new();
    let mut big = course("crs", "1.0.0", "One");
    big.push((
        "01-basics/huge.bin".to_string(),
        vec![0u8; bundle::MAX_FILE_BYTES + 1],
    ));
    let e = env.plan("crs", "1.0.0", &big, &upload()).unwrap_err();
    assert_eq!(e.status(), 422);
    assert!(e.to_string().contains("size limit"), "{e}");

    env.install("crs", "1.0.0", "One", &upload());
    env.raw()
        .execute(
            "INSERT INTO cm_log (at, actor_user_id, action, course_id, source_id, outcome, data_json) \
             VALUES (0, NULL, 'x', 'crs', NULL, 'ok', 'not json')",
            [],
        )
        .unwrap();
    assert!(env.store.log("crs", 50).is_err());
}

/// Plan 2e.1 review I1: a new course's rule is held to E10 inside the
/// install's own transaction, so an id with assignments from when a
/// server bundled it can't be installed hidden from its assignee, even
/// if the vetting's early check raced an assignment.
#[test]
fn a_new_courses_rule_cannot_hide_it_from_an_assignee() {
    use trainer::courses::targets::Target;
    use trainer::courses::visibility::{Mode, Visibility};
    let env = Env::new();
    // Assigned while there was no row (as for a bundled course).
    env.store
        .assign(
            "greet",
            None,
            &[Target::User("u-mel".into())],
            None,
            Some("u-admin"),
        )
        .unwrap();
    let files = course("greet", "1.0.0", "Greet");
    let plan = env.plan("greet", "1.0.0", &files, &Origin::Upload).unwrap();
    assert!(matches!(plan, InstallPlan::New { .. }), "{plan:?}");
    let only_ada = Visibility {
        mode: Mode::Only(vec![Target::User("u-ada".into())]),
    };
    let e = env
        .store
        .record_install_with_visibility(
            "greet",
            "1.0.0",
            &plan,
            &Origin::Upload,
            &serde_json::json!({}),
            Some("u-admin"),
            Some(&only_ada),
        )
        .unwrap_err();
    assert!(matches!(e, Refusal::Conflict(_)), "{e:?}");
    assert!(e.to_string().contains("That would hide greet from"), "{e}");
    assert!(
        env.store.course("greet").unwrap().is_none(),
        "nothing recorded"
    );
    assert!(env.store.check_import_rule("greet", &only_ada).is_err());
    // A rule that reaches the assignee is fine.
    let with_mel = Visibility {
        mode: Mode::Only(vec![Target::User("u-mel".into())]),
    };
    env.store.check_import_rule("greet", &with_mel).unwrap();
    env.store
        .record_install_with_visibility(
            "greet",
            "1.0.0",
            &plan,
            &Origin::Upload,
            &serde_json::json!({}),
            Some("u-admin"),
            Some(&with_mel),
        )
        .unwrap();
}
