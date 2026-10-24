//! `deploy/compose.yml` is what `deploy/render-compose.sh` writes for the
//! deployed capacity (8 slots, a 3g floor), so the two can't drift; the
//! script sizes everything from the one number; and `deploy/compose.prev.yml`
//! is the stack it replaces (Plan 2d's), for rollback.

use std::path::Path;
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn render(env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(Path::new(ROOT).join("deploy/render-compose.sh"))
        .arg("--stdout");
    // Only what the test sets: none of the script's inputs from the
    // caller's own environment.
    for (k, _) in std::env::vars_os() {
        if k.to_str()
            .is_some_and(|k| k.starts_with("TRAINER_SANDBOX_"))
        {
            cmd.env_remove(&k);
        }
    }
    cmd.env_remove("TRAINER_IMAGE");
    cmd.envs(env.iter().copied());
    cmd.output().expect("bash runs")
}

fn rendered(env: &[(&str, &str)]) -> String {
    let out = render(env);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A number the script sets, such as `baseline_mb=384`.
fn script_number(name: &str) -> u64 {
    let script = std::fs::read_to_string(Path::new(ROOT).join("deploy/render-compose.sh")).unwrap();
    let prefix = format!("{name}=");
    script
        .lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .unwrap_or_else(|| panic!("render-compose.sh sets {name}"))
        .parse()
        .unwrap()
}

/// The formula for `slots` slots of `memory` and `scratch` MiB.
fn formula(slots: u64, memory: u64, scratch: u64) -> u64 {
    slots * (memory + scratch + script_number("overhead_mb")) + script_number("baseline_mb")
}

#[test]
fn committed_compose_is_the_rendered_one_for_eight_slots() {
    let committed = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.yml")).unwrap();
    assert_eq!(
        rendered(&[
            ("TRAINER_SANDBOX_SLOTS", "8"),
            ("TRAINER_SANDBOX_MEM_LIMIT", "3g")
        ]),
        committed,
        "deploy/compose.yml has drifted: run deploy/render-compose.sh"
    );
    // With nothing set, the defaults are the same 8 slots and 3g.
    assert_eq!(rendered(&[]), committed);
    // 8 slots deploy with the approved 3g, the floor above the formula.
    assert!(formula(8, 256, 24) < 3072);
    assert!(committed.contains("    mem_limit: 3g\n"), "{committed}");
    assert!(committed.contains("- /sandbox/7:size=24m,"), "{committed}");
    assert!(!committed.contains("/sandbox/8:"), "{committed}");
    assert!(
        committed.contains("      - --sandbox-slots\n      - \"8\"\n"),
        "{committed}"
    );
}

/// The image a compose file names.
fn image(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("    image: "))
        .expect("the compose names an image")
}

/// The image the rollback stack pins: the previous stack's. Each deploy
/// changes this one line when the rollback moves on.
const PREV_IMAGE: &str = "trainer-local:2026-10-24-cb766e0";

/// The time zone lines the previous stack set and this one no longer does.
const TZ_LINES: &str = "    environment:\n      - TZ=Australia/Sydney\n";

/// `text` as this script renders it now: without the time zone lines.
fn without_tz(text: &str) -> String {
    text.replace(TZ_LINES, "")
}

/// The rollback stack is the one this compose replaces: the previous
/// stack, which differs from this one only in its image (P15), plus the
/// time zone this one no longer sets. So it goes back as it was
/// (deploy/README.md, "Rollback").
#[test]
fn the_previous_compose_is_a_whole_rollback() {
    let prev = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.prev.yml")).unwrap();
    let now = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.yml")).unwrap();
    assert_eq!(image(&prev), PREV_IMAGE);
    assert_ne!(image(&prev), image(&now));
    // The previous stack was this script's output for its image, and the
    // time zone it then set.
    assert!(
        prev.contains(TZ_LINES),
        "compose.prev.yml sets no time zone"
    );
    assert_eq!(
        rendered(&[("TRAINER_IMAGE", PREV_IMAGE)]),
        without_tz(&prev),
        "compose.prev.yml is not the stack PREV_IMAGE names"
    );
    let before = without_tz(&prev);
    let differ: Vec<(&str, &str)> = before
        .lines()
        .zip(now.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(before.lines().count(), now.lines().count());
    assert_eq!(differ.len(), 1, "{differ:?}");
    assert!(differ[0].0.starts_with("    image: "), "{differ:?}");
    for same in [
        "container_name: trainer",
        "/mnt/docker-data/data/trainer:/data",
    ] {
        assert!(prev.contains(same) && now.contains(same), "{same}");
    }
}

/// The server sets no time zone: nothing in the product reads one, and a
/// deployment that needs one says so in its own file.
#[test]
fn compose_sets_no_time_zone() {
    let committed = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.yml")).unwrap();
    let script = std::fs::read_to_string(Path::new(ROOT).join("deploy/render-compose.sh")).unwrap();
    for (name, text) in [
        ("rendered", rendered(&[])),
        ("deploy/compose.yml", committed),
        ("deploy/render-compose.sh", script),
    ] {
        for banned in ["TZ=", "Australia/", "environment:"] {
            assert!(!text.contains(banned), "{name} contains {banned}");
        }
    }
}

#[test]
fn the_memory_floor_wins_only_while_it_is_larger() {
    let four = ("TRAINER_SANDBOX_SLOTS", "4");
    let text = rendered(&[four, ("TRAINER_SANDBOX_MEM_LIMIT", "2g")]);
    assert!(text.contains("    mem_limit: 2g\n"), "{text}");
    let text = rendered(&[four, ("TRAINER_SANDBOX_MEM_LIMIT", "1024m")]);
    let mem = formula(4, 256, 24);
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");
    let text = rendered(&[
        ("TRAINER_SANDBOX_SLOTS", "8"),
        ("TRAINER_SANDBOX_MEM_LIMIT", "2g"),
    ]);
    let mem = formula(8, 256, 24);
    assert!(mem > 2048);
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");
}

#[test]
fn one_number_sizes_the_slots_mounts_and_memory() {
    let text = rendered(&[
        ("TRAINER_SANDBOX_SLOTS", "8"),
        ("TRAINER_SANDBOX_MEM_LIMIT", "2g"),
    ]);
    let mounts: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("- /sandbox/"))
        .collect();
    let want: Vec<String> = (0..8)
        .map(|i| format!("- /sandbox/{i}:size=24m,mode=0700,uid=1000,gid=1000"))
        .collect();
    assert_eq!(mounts, want);
    assert!(
        text.contains("      - --sandbox-slots\n      - \"8\"\n"),
        "{text}"
    );
    let mem = formula(8, 256, 24);
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");

    let text = rendered(&[
        ("TRAINER_SANDBOX_SLOTS", "2"),
        ("TRAINER_SANDBOX_SLOT_MEMORY_MB", "512"),
        ("TRAINER_SANDBOX_SLOT_SCRATCH_MB", "32"),
        ("TRAINER_IMAGE", "trainer-local:test"),
        ("TRAINER_SANDBOX_MEM_LIMIT", "1g"),
    ]);
    assert!(text.contains("    image: trainer-local:test\n"), "{text}");
    assert!(text.contains("- /sandbox/1:size=32m,"), "{text}");
    assert!(!text.contains("/sandbox/2:"), "{text}");
    assert!(
        text.contains("      - --sandbox-slot-memory-mb\n      - \"512\"\n"),
        "{text}"
    );
    let mem = formula(2, 512, 32);
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");
}

#[test]
fn bad_capacity_numbers_are_refused() {
    for (k, v, why) in [
        ("TRAINER_SANDBOX_SLOTS", "eight", "not a whole number"),
        ("TRAINER_SANDBOX_SLOTS", "0", "must be from 1 to 64"),
        ("TRAINER_SANDBOX_SLOTS", "65", "must be from 1 to 64"),
        // 2^64 + 4 would wrap to 4 in bash arithmetic.
        (
            "TRAINER_SANDBOX_SLOTS",
            "18446744073709551620",
            "not a whole number",
        ),
        ("TRAINER_SANDBOX_SLOTS", "4; rm -rf /", "not a whole number"),
        (
            "TRAINER_IMAGE",
            "x:1\n    privileged: true",
            "not an image name:tag",
        ),
        ("TRAINER_IMAGE", "trainer-local", "not an image name:tag"),
        ("TRAINER_SANDBOX_MEM_LIMIT", "lots", "not a size"),
        ("TRAINER_SANDBOX_MEM_LIMIT", "2G; x", "not a size"),
        (
            "TRAINER_SANDBOX_SLOT_SCRATCH_MB",
            "8",
            "must be from 16 to 1024",
        ),
    ] {
        let out = render(&[(k, v)]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{k}={v}");
        assert!(err.contains(k) && err.contains(why), "{k}={v}: {err}");
        assert!(out.stdout.is_empty(), "{k}={v}");
    }
}

/// Plan 2e.1: the deployable server ships with no courses. The image
/// copies no `modules/`, its entrypoint passes no `--modules`, and nothing
/// in `deploy/` passes one either: courses are imported after install.
#[test]
fn the_image_ships_with_no_courses() {
    let dockerfile = std::fs::read_to_string(Path::new(ROOT).join("Dockerfile")).unwrap();
    let code: Vec<&str> = dockerfile
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    assert!(
        !code.iter().any(|l| l.contains("/app/modules")),
        "the image holds no modules folder"
    );
    assert!(
        !code.iter().any(|l| l.trim_start().starts_with("COPY")
            && l.split_whitespace().nth(1) == Some("modules")),
        "the image copies no modules/"
    );
    let entry = code
        .iter()
        .find(|l| l.starts_with("ENTRYPOINT"))
        .expect("the Dockerfile has an ENTRYPOINT");
    assert!(entry.contains("\"serve\""), "{entry}");
    assert!(!entry.contains("--modules"), "{entry}");
    for f in ["compose.yml", "compose.prev.yml", "render-compose.sh"] {
        let text = std::fs::read_to_string(Path::new(ROOT).join("deploy").join(f)).unwrap();
        assert!(!text.contains("--modules"), "deploy/{f} passes --modules");
        assert!(
            !text.contains("/app/modules"),
            "deploy/{f} names /app/modules"
        );
    }
}
