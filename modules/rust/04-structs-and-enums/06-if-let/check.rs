// Checks the if-let lesson: entry is split at the first ": " with if let,
// printing `<source> says <message>`, or `no source: <entry>` when there is
// no ": ". The check also runs copies with other entries.
use checkkit::*;

fn main() {
    let lesson = Lesson::open();
    let src = &lesson.source;
    let squeezed: String = code_only(src).split_whitespace().collect();
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["cron says nightly backup started"], "") {
        return;
    }
    if !squeezed.contains("iflet") {
        fail("split entry with if let: `if let Some(…) = entry.split_once(\": \") { … } else { … }`");
        return;
    }
    let cases = [
        ("sshd: login failed", "sshd says login failed"),
        ("db: retry: 3", "db says retry: 3"),
        ("kernel panic", "no source: kernel panic"),
        ("a:b", "no source: a:b"),
    ];
    let mut runs = Vec::new();
    for (entry, _) in cases {
        let Some(variant) = set_let(src, "entry", &format!("{entry:?}")) else {
            fail("keep the line let entry = \"cron: nightly backup started\"; at the top of main");
            return;
        };
        let Some(ran) = lesson.run(&variant) else { return };
        runs.push(ran);
    }
    if runs.iter().all(|r| r.lines() == ["cron says nightly backup started"]) {
        fail("your program prints `cron says nightly backup started` for every entry the check tried: split entry itself, don't type the line in");
        return;
    }
    for ((entry, want), ran) in cases.iter().zip(&runs) {
        if !expect_lines(ran, &[want], &format!("with entry = {entry:?}")) {
            return;
        }
    }
}
