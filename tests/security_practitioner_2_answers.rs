//! Security Practitioner, part 2's choice keys and typed answers (course
//! plan section 31, item 8; AUTHORING section 13): each choice lesson's right
//! letters, spread evenly over a to d, the right option never the longest,
//! and the typed name answer accepting its listed variants, a lead-in and a
//! reason, and rejecting the likely wrong answers. Each case is graded by the
//! lesson's real check, read from `modules/security-practitioner-2`.

use std::path::Path;
use trainer::check::{run_check, CheckContext, CheckSpec};
use trainer::module::{load_module, Lesson, Module};

fn module() -> Module {
    load_module(Path::new("modules/security-practitioner-2"))
        .unwrap_or_else(|e| panic!("security-practitioner-2 loads: {e:?}"))
}

fn lesson<'a>(m: &'a Module, dir: &str) -> &'a Lesson {
    m.lessons()
        .find(|l| l.lesson_dir == dir)
        .unwrap_or_else(|| panic!("{dir} missing"))
}

/// Grades `input` in `dir`, an `answer` lesson.
fn passes(m: &Module, dir: &str, input: &str) -> bool {
    let l = lesson(m, dir);
    let tmp = tempfile::tempdir().unwrap();
    let ctx = CheckContext {
        module_dir: &m.root,
        lesson_dir: &l.dir,
        work_dir: tmp.path(),
        answer: Some(input),
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    run_check(&l.check, &ctx).passed
}

fn trial(m: &Module, dir: &str, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(passes(m, dir, a), "{dir}: {a:?} should pass");
    }
    for a in fail {
        assert!(!passes(m, dir, a), "{dir}: {a:?} should fail");
    }
}

#[test]
fn part_2_choice_keys() {
    let m = module();
    let want: &[(&str, &[&str])] = &[
        ("01-malware-families", &["c"]),
        ("02-indicators-of-compromise", &["a"]),
        ("03-network-attacks", &["d"]),
        ("04-physical-and-social-attacks", &["b"]),
        ("05-injection", &["d"]),
        ("07-traversal-and-forgery", &["a"]),
        ("08-privilege-escalation", &["c"]),
        ("09-credential-attacks", &["b"]),
    ];
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let got: Vec<(&str, Vec<&str>)> = keys
        .iter()
        .map(|(d, k)| (d.as_str(), k.iter().map(String::as_str).collect()))
        .collect();
    let want: Vec<(&str, Vec<&str>)> = want.iter().map(|(d, k)| (*d, k.to_vec())).collect();
    assert_eq!(got, want);

    let mut counts = std::collections::BTreeMap::new();
    for (_, k) in &keys {
        for letter in k.iter().flat_map(|k| k.split(',')) {
            *counts.entry(letter.to_string()).or_insert(0) += 1;
        }
    }
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 2),
            ("b".to_string(), 2),
            ("c".to_string(), 2),
            ("d".to_string(), 2)
        ]
    );
}

#[test]
fn part_2_correct_option_is_never_the_longest() {
    let m = module();
    let mut seen = 0;
    for l in m.lessons() {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        for (i, item) in items.iter().enumerate() {
            let len = |want: bool| {
                item.options
                    .iter()
                    .filter(|o| o.correct == want)
                    .map(|o| o.text.chars().count())
                    .max()
                    .unwrap()
            };
            assert!(
                len(false) >= len(true),
                "{} item {}: the correct option is the longest ({} against {})",
                l.lesson_dir,
                i + 1,
                len(true),
                len(false)
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 8);
}

/// read-the-indicators: U(svch0st.exe; also svch0st, any capitals).
/// svchost.exe, Windows' own process with an o, fails; so do the borrowed
/// tools, the parent app and a second name after the first.
#[test]
fn read_the_indicators_answer() {
    let m = module();
    trial(
        &m,
        "11-read-the-indicators",
        &[
            "svch0st.exe",
            "svch0st",
            "SVCH0ST.EXE",
            "Svch0st.exe",
            "svch0st.exe.",
            "`svch0st.exe`",
            "it's svch0st.exe",
            "It's svch0st.exe!",
            "I think it's svch0st.exe",
            "the process svch0st.exe",
            "svch0st.exe process",
            "C:\\Users\\kenji\\AppData\\Local\\Temp\\svch0st.exe",
            "%TEMP%\\svch0st.exe",
            "svch0st.exe, because it runs from Temp",
            "svch0st.exe because it runs from Temp",
            "svch0st.exe - a fake svchost with a zero",
            "svch0st.exe (it's in Temp, not System32)",
            "svch0st.exe, not svchost.exe",
            "svch0st.exe: zero instead of o",
            "svch0st.exe, started by powershell",
            "svch0st.exe imitating svchost.exe",
            "svch0st.exe from the Temp folder",
            "svch0st.exe — misspelt, in Temp",
            "Temp\\svch0st.exe",
            "temp/svch0st.exe",
            "C:/Users/kenji/AppData/Local/Temp/svch0st.exe",
            "\\Users\\kenji\\AppData\\Local\\Temp\\svch0st.exe",
            "the malware is svch0st.exe",
            "The malware is Temp\\svch0st.exe.",
            "the process is svch0st",
            "malware: svch0st.exe",
            "svch0st.exe (PID 3410)",
            "svch0st.exe, PID 3410",
            "svch0st.exe (3410)",
            "svch0st.exe, the fake svchost",
            "svch0st.exe - the one in Temp",
        ],
        &[
            "svchost.exe",
            "svchost",
            "SVCHOST.EXE",
            "svchOst.exe",
            "powershell.exe",
            "powershell",
            "calcsheet.exe",
            "explorer.exe",
            "services.exe",
            "rates-nov.xlsm",
            "updater",
            "203.0.113.250",
            "svch0st.exe and powershell.exe",
            "svch0st.exe, powershell.exe",
            "svch0st, calcsheet.exe",
            "svch0st.exe or svchost.exe",
            "powershell.exe, svch0st.exe",
            "svch0st.exe.exe",
            "svch0st.exe, the svchost one",
            "svch0st.exe, the powershell.exe",
            "svch0st.exe (the calcsheet.exe too)",
            "the malware is svchost.exe",
            "Temp\\svchost.exe",
            "System32\\svch0st.exe",
            "svch0st.exe, svchost.exe",
            "svch0st.exe and svchost.exe",
            "svch0st.ex",
            "",
        ],
    );
}
