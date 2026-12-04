// Checks the enums lesson: enum Disk { Fine, Low(u32), Full } and
// disk_state(free_mb: u32) -> Disk (0 is Full, under 1000 is Low holding
// the MB, else Fine). main's three lines must print, then hidden tests call
// disk_state with other amounts and compare with matches!, so the enum
// needs no PartialEq.
use checkkit::*;

const TESTS: &str = r#"
    #[test]
    fn disk_state_works() {
        let cases: [(u32, &str); 5] = [(1000, "Disk::Fine"), (999, "Disk::Low(999)"), (1, "Disk::Low(1)"), (0, "Disk::Full"), (50000, "Disk::Fine")];
        for (mb, want) in cases {
            let got: Disk = disk_state(mb);
            let ok = match mb {
                0 => matches!(got, Disk::Full),
                1 => matches!(got, Disk::Low(1)),
                999 => matches!(got, Disk::Low(999)),
                _ => matches!(got, Disk::Fine),
            };
            if !ok {
                if mb == 1000 {
                    fail("disk_state(1000) should give Disk::Fine: 1000 MB or more is Fine, and only under 1000 is Low");
                } else {
                    fail(&format!("disk_state({mb}) should give {want}"));
                }
                return;
            }
        }
    }
"#;

fn main() {
    let mut lesson = Lesson::open();
    let src = lesson.source.clone();
    if !has_code(&src, "enum Disk") {
        fail("define the enum Disk above main, with the variants Fine, Low(u32) and Full");
        return;
    }
    if !has_code(&src, "fn disk_state") {
        fail("write the function disk_state above main, starting with the line `fn disk_state(free_mb: u32) -> Disk {`");
        return;
    }
    let Some(ran) = lesson.run_main() else { return };
    if !expect_lines(&ran, &["Fine", "Low(350)", "Full"], "") {
        return;
    }
    lesson.keep_hint = "keep the names the lesson gives: `enum Disk` with the variants `Fine`, `Low(u32)` and `Full`, and the first line `fn disk_state(free_mb: u32) -> Disk`".to_string();
    lesson.test(&src, TESTS, "");
}
