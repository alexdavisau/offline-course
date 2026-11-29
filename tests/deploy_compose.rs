//! `deploy/compose.yml` is what `deploy/render-compose.sh` writes for the
//! default capacity (8 slots, a 3g floor, 2 CPUs, the placeholder origin), so the two can't drift; the
//! script sizes everything from the one number; and `deploy/compose.prev.yml`
//! is the stack it replaces (Plan 2d's), for rollback.

use std::path::Path;
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn render(env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(Path::new(ROOT).join("deploy/render-compose.sh"))
        .arg("--stdout");
    // PATH set on the command itself: Rust then searches it before System32 on Windows,
    // whose bash.exe is the WSL launcher, not Git Bash.
    cmd.env("PATH", std::env::var_os("PATH").unwrap_or_default());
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
    cmd.env_remove("TRAINER_PUBLIC_ORIGINS");
    cmd.env_remove("TRAINER_TRUSTED_PROXY");
    cmd.env_remove("TRAINER_CPUS");
    cmd.envs(env.iter().copied());
    cmd.output().expect("bash runs")
}

/// The placeholder origin the committed example is rendered with.
const PLACEHOLDER: &str = "https://trainer.example.org";

/// `render`, with the placeholder origin unless the test gives its own.
fn render_with_origin(env: &[(&str, &str)]) -> Output {
    let mut all = env.to_vec();
    if !all.iter().any(|(k, _)| *k == "TRAINER_PUBLIC_ORIGINS") {
        all.push(("TRAINER_PUBLIC_ORIGINS", PLACEHOLDER));
    }
    render(&all)
}

fn rendered(env: &[(&str, &str)]) -> String {
    let out = render_with_origin(env);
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
    // With only the origin set, the defaults are the same 8 slots, 3g and 2 CPUs.
    assert_eq!(rendered(&[]), committed);
    assert!(committed.contains("    cpus: \"2\"\n"), "{committed}");
    // 8 slots deploy with the approved 3g, the floor above the formula.
    assert!(formula(8, 256, 24) < 3072);
    assert!(committed.contains("    mem_limit: 3g\n"), "{committed}");
    assert!(committed.contains("- /sandbox/7:size=24m,"), "{committed}");
    assert!(!committed.contains("/sandbox/8:"), "{committed}");
    assert!(
        committed.contains("      - --sandbox-slots\n      - \"8\"\n"),
        "{committed}"
    );
    // "Get the app" reads the packages from the data volume.
    assert!(
        committed.contains("      - --downloads-dir\n      - /data/downloads\n"),
        "{committed}"
    );
}

/// The origins and proxy are the deployer's: given, they become the flags in
/// that order; no proxy given, none is trusted. The origin is required.
#[test]
fn origins_and_proxy_come_from_the_environment() {
    let text = rendered(&[
        (
            "TRAINER_PUBLIC_ORIGINS",
            "http://192.0.2.22:8747 http://trainer.local:8747 https://trainer.example.org",
        ),
        ("TRAINER_TRUSTED_PROXY", "192.0.2.80/32"),
        ("TRAINER_IMAGE", "trainer-local:x"),
    ]);
    let flags: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .skip_while(|l| *l != "command:")
        .skip(1)
        .take_while(|l| *l != "- --downloads-dir")
        .collect();
    assert_eq!(
        flags,
        [
            "- --public-origin",
            "- http://192.0.2.22:8747",
            "- --public-origin",
            "- http://trainer.local:8747",
            "- --public-origin",
            "- https://trainer.example.org",
            "- --trusted-proxy",
            "- 192.0.2.80/32",
        ]
    );
    assert!(!text.contains("was not set"), "{text}");

    let text = rendered(&[("TRAINER_IMAGE", "trainer-local:x")]);
    assert!(
        text.contains("      - --public-origin\n      - https://trainer.example.org\n"),
        "{text}"
    );
    assert_eq!(text.matches("--public-origin").count(), 1, "{text}");
    assert!(!text.contains("- --trusted-proxy"), "{text}");
    assert!(text.contains("TRAINER_TRUSTED_PROXY was not set"), "{text}");
}

/// No silent placeholder: a render without the origins stops with a message.
#[test]
fn rendering_without_the_origins_fails_loudly() {
    for value in [None, Some(""), Some("  \t ")] {
        let env: Vec<(&str, &str)> = value
            .map(|v| ("TRAINER_PUBLIC_ORIGINS", v))
            .into_iter()
            .collect();
        let out = render(&env);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{value:?}");
        assert!(err.contains("TRAINER_PUBLIC_ORIGINS is not set"), "{err}");
        assert!(out.stdout.is_empty(), "{value:?}");
    }
}

/// The CPU limit is a setting, so a small host can lower it and the live
/// server can keep 6.
#[test]
fn cpus_is_a_setting() {
    assert!(rendered(&[("TRAINER_CPUS", "6")]).contains("    cpus: \"6\"\n"));
    assert!(rendered(&[("TRAINER_CPUS", "0.5")]).contains("    cpus: \"0.5\"\n"));
    for v in ["0", "0.0", "lots", "-1", "2; x", "1e3"] {
        let out = render_with_origin(&[("TRAINER_CPUS", v)]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "TRAINER_CPUS={v:?}");
        assert!(err.contains("TRAINER_CPUS"), "{v:?}: {err}");
        assert!(out.stdout.is_empty(), "{v:?}");
    }
}

/// Anything that is not an origin or an address is refused before it can
/// reach the YAML.
#[test]
fn bad_origins_and_proxies_are_refused() {
    for (k, v) in [
        ("TRAINER_PUBLIC_ORIGINS", "ftp://x.example.org"),
        ("TRAINER_PUBLIC_ORIGINS", "https://x.example.org\n - --evil"),
        ("TRAINER_TRUSTED_PROXY", "proxy; rm -rf /"),
    ] {
        let out = render_with_origin(&[(k, v)]);
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{k}={v}");
        assert!(err.contains(k), "{k}={v}: {err}");
        assert!(out.stdout.is_empty(), "{k}={v}");
    }
}

/// The image a compose file names.
fn image(text: &str) -> &str {
    text.lines()
        .find_map(|l| l.strip_prefix("    image: "))
        .expect("the compose names an image")
}

/// The image the rollback stack pins: the previous stack's. Each deploy
/// changes this one line when the rollback moves on.
const PREV_IMAGE: &str = "trainer-local:2026-11-23-e0d9a41";

/// The rollback stack is the one this compose replaces: the previous
/// stack, which differs from this one only in its image (P15). So it goes
/// back as it was (deploy/README.md, "Rollback").
#[test]
fn the_previous_compose_is_a_whole_rollback() {
    let prev = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.prev.yml")).unwrap();
    let now = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.yml")).unwrap();
    assert_eq!(image(&prev), PREV_IMAGE);
    assert_ne!(image(&prev), image(&now));
    // The previous stack was this script's output for its image.
    assert_eq!(
        rendered(&[("TRAINER_IMAGE", PREV_IMAGE)]),
        prev,
        "compose.prev.yml is not the stack PREV_IMAGE names"
    );
    let before = prev.clone();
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
        let out = render_with_origin(&[(k, v)]);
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
