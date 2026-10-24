//! Plan 2g Task 8: the course packages a scratch server imports for the
//! Insights browser walk (`task-8-scratch.sh` in the plan's workspace).
//! Ignored, so no gate runs it; the script runs it with
//! `INSIGHTS_SCRATCH_DIR` set. It builds the same `demo` course the
//! Insights tests use ([`insights::demo_files`]), at 1.0.0 and as a
//! 1.1.0 update that raises `L3` to revision 2, plus a course whose title
//! is 200 characters with no spaces (Review Focus 4).

#[path = "support/zips.rs"]
mod zips;

#[path = "support/insights.rs"]
mod insights;

use std::path::PathBuf;

use insights::{demo_files, DEMO, DEMO_TITLE, DEMO_VERSION};
use zips::{zip_course, Files};

/// `files` with `module.toml`'s id, title and version changed.
fn renamed(mut files: Files, id: &str, title: &str, version: &str) -> Files {
    for (path, bytes) in &mut files {
        if path == "module.toml" {
            let text = String::from_utf8(bytes.clone()).expect("module.toml is text");
            *bytes = text
                .replace(&format!("id = \"{DEMO}\""), &format!("id = \"{id}\""))
                .replace(
                    &format!("title = \"{DEMO_TITLE}\""),
                    &format!("title = \"{title}\""),
                )
                .replace(
                    &format!("version = \"{DEMO_VERSION}\""),
                    &format!("version = \"{version}\""),
                )
                .into_bytes();
        }
    }
    files
}

#[test]
#[ignore = "writes the scratch server's course packages; run by task-8-scratch.sh"]
fn write_scratch_packages() {
    let dir = PathBuf::from(
        std::env::var("INSIGHTS_SCRATCH_DIR").expect("INSIGHTS_SCRATCH_DIR names a folder"),
    );
    std::fs::create_dir_all(&dir).expect("the folder can be made");
    let write = |name: &str, prefix: &str, files: &Files| {
        std::fs::write(dir.join(name), zip_course(&format!("{prefix}/"), files))
            .expect("the package is written");
    };
    write("demo-1.0.0.zip", DEMO, &demo_files([1, 1, 1]));
    write(
        "demo-1.1.0.zip",
        DEMO,
        &renamed(demo_files([1, 1, 2]), DEMO, DEMO_TITLE, "1.1.0"),
    );
    let wide = format!("Unbroken{}", "W".repeat(192));
    assert_eq!(wide.chars().count(), 200);
    write(
        "wide-1.0.0.zip",
        "wide",
        &renamed(demo_files([1, 1, 1]), "wide", &wide, DEMO_VERSION),
    );
}
