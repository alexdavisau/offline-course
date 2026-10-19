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

/// The baseline the script adds to the slots' memory.
fn baseline_mb() -> u64 {
    let script = std::fs::read_to_string(Path::new(ROOT).join("deploy/render-compose.sh")).unwrap();
    script
        .lines()
        .find_map(|l| l.strip_prefix("baseline_mb="))
        .expect("render-compose.sh sets baseline_mb")
        .parse()
        .unwrap()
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
    let mem = 8 * (256 + 24) + baseline_mb();
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");

    let text = rendered(&[
        ("TRAINER_SANDBOX_SLOTS", "2"),
        ("TRAINER_SANDBOX_SLOT_MEMORY_MB", "512"),
        ("TRAINER_SANDBOX_SLOT_SCRATCH_MB", "32"),
        ("TRAINER_IMAGE", "trainer-local:test"),
    ]);
    assert!(text.contains("    image: trainer-local:test\n"), "{text}");
    assert!(text.contains("- /sandbox/1:size=32m,"), "{text}");
    assert!(!text.contains("/sandbox/2:"), "{text}");
    assert!(
        text.contains("      - --sandbox-slot-memory-mb\n      - \"512\"\n"),
        "{text}"
    );
    let mem = 2 * (512 + 32) + baseline_mb();
    assert!(text.contains(&format!("    mem_limit: {mem}m\n")), "{text}");
}

#[test]
fn bad_capacity_numbers_are_refused() {
    for (k, v, why) in [
        ("TRAINER_SANDBOX_SLOTS", "eight", "not a whole number"),
        ("TRAINER_SANDBOX_SLOTS", "0", "must be from 1 to 64"),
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
