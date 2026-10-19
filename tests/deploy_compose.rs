//! `deploy/compose.yml` is what `deploy/render-compose.sh` writes for the
//! deployed capacity (4 slots), so the two can't drift; and the script sizes
//! everything from the one number.

use std::path::Path;
use std::process::{Command, Output};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn render(env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new("bash");
    cmd.arg(Path::new(ROOT).join("deploy/render-compose.sh"))
        .arg("--stdout");
    for k in [
        "TRAINER_SANDBOX_SLOTS",
        "TRAINER_SANDBOX_SLOT_MEMORY_MB",
        "TRAINER_SANDBOX_SLOT_SCRATCH_MB",
        "TRAINER_IMAGE",
    ] {
        cmd.env_remove(k);
    }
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
fn committed_compose_is_the_rendered_one_for_four_slots() {
    let committed = std::fs::read_to_string(Path::new(ROOT).join("deploy/compose.yml")).unwrap();
    assert_eq!(
        rendered(&[("TRAINER_SANDBOX_SLOTS", "4")]),
        committed,
        "deploy/compose.yml has drifted: run deploy/render-compose.sh"
    );
    // With nothing set, the default is the same 4 slots.
    assert_eq!(rendered(&[]), committed);
    // 4 slots deploy with the approved 2g, the floor above the formula.
    assert!(formula(4, 256, 24) < 2048);
    assert!(committed.contains("    mem_limit: 2g\n"), "{committed}");
}

#[test]
fn the_memory_floor_wins_only_while_it_is_larger() {
    let text = rendered(&[("TRAINER_SANDBOX_MEM_LIMIT", "3g")]);
    assert!(text.contains("    mem_limit: 3g\n"), "{text}");
    let text = rendered(&[("TRAINER_SANDBOX_MEM_LIMIT", "1024m")]);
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
    let text = rendered(&[("TRAINER_SANDBOX_SLOTS", "8")]);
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
