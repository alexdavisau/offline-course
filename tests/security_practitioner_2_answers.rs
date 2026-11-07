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
        ("01-ai-attack-surface", &["c"]),
        ("02-poisoning-and-manipulation", &["b", "d"]),
        ("03-prompt-injection", &["a"]),
        ("05-data-loss-and-privacy", &["d", "a"]),
        ("06-hallucination-bias-explainability", &["b", "c"]),
        ("07-agents-and-code-execution", &["a"]),
        ("01-cloud-architecture", &["c", "b"]),
        ("03-on-prem-ot-air-gap", &["d", "a"]),
        ("04-logical-and-physical-segmentation", &["c", "b"]),
        ("05-technical-considerations", &["b", "d"]),
        ("06-business-considerations", &["a", "c"]),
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
    // Reading the signs: two of each. AI threats has nine items, so one
    // letter (a) has three. Architecture choices has ten: a 2, b 3, c 3,
    // d 2. The part stays within one of even.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 7),
            ("b".to_string(), 7),
            ("c".to_string(), 7),
            ("d".to_string(), 6)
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
    assert_eq!(seen, 27);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either.
#[test]
fn part_2_correct_option_is_rarely_the_shortest() {
    let m = module();
    let mut per_chapter: std::collections::BTreeMap<String, (usize, usize)> =
        std::collections::BTreeMap::new();
    for l in m.lessons() {
        let CheckSpec::Choice { items } = &l.check else {
            continue;
        };
        let e = per_chapter.entry(l.chapter_dir.clone()).or_default();
        for item in items {
            let len = |o: &&trainer::check::ChoiceOption| o.text.chars().count();
            let right = item
                .options
                .iter()
                .filter(|o| o.correct)
                .map(|o| len(&o))
                .max();
            let wrong = item
                .options
                .iter()
                .filter(|o| !o.correct)
                .map(|o| len(&o))
                .min();
            e.0 += 1;
            if right < wrong {
                e.1 += 1;
            }
        }
    }
    assert_eq!(per_chapter.len(), 3);
    for (chapter, (items, shortest)) in per_chapter {
        assert!(
            shortest <= items / 3,
            "{chapter}: the right option is the shortest in {shortest} of {items} items (at most {})",
            items / 3
        );
    }
}

/// read-the-indicators: U(svch0st.exe; also svch0st, any capitals).
/// svchost.exe, Windows' own process with an o, fails; so do the borrowed
/// tools, the parent app and a second name after the first. A reason may
/// compare it with svchost ("the svchost one", "the svchost lookalike"), but
/// "the svchost.exe" or another process named as the answer fails.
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
            "svch0st.exe, the svchost one",
            "svch0st.exe, the svchost lookalike",
            "svch0st.exe, the svchost.exe lookalike",
            "svch0st.exe, the svchost imitation",
            "svch0st.exe, the real svchost is in System32",
            "svch0st.exe (the svchost copy in Temp)",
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
            "svch0st.exe, the svchost.exe",
            "svch0st.exe, the svchost",
            "svch0st.exe, the powershell.exe",
            "svch0st.exe, the powershell one",
            "svch0st.exe, the calcsheet lookalike",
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

/// Grades `input` in box `item` of `dir`'s `answers` check, every other box
/// empty.
fn passes_box(m: &Module, dir: &str, item: usize, input: &str) -> bool {
    let l = lesson(m, dir);
    let CheckSpec::Answers { items } = &l.check else {
        panic!("{dir} isn't an answers lesson");
    };
    let mut boxes = vec![String::new(); items.len()];
    boxes[item] = input.to_string();
    let tmp = tempfile::tempdir().unwrap();
    let ctx = CheckContext {
        module_dir: &m.root,
        lesson_dir: &l.dir,
        work_dir: tmp.path(),
        answer: None,
        answers: Some(&boxes),
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    };
    run_check(&l.check, &ctx).criteria.unwrap()[item].passed
}

fn box_trial(m: &Module, dir: &str, item: usize, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(
            passes_box(m, dir, item, a),
            "{dir} box {item}: {a:?} should pass"
        );
    }
    for a in fail {
        assert!(
            !passes_box(m, dir, item, a),
            "{dir} box {item}: {a:?} should fail"
        );
    }
}

/// review-the-support-bot: each box takes its name from the fixed list (and
/// natural ways of saying it), and rejects its neighbours on the list. Box d
/// never takes prompt injection, and box e never takes jailbreaking. The
/// stretch takes a control that stops incident e and rejects vague ones.
#[test]
fn review_the_support_bot_answers() {
    let m = module();
    let dir = "08-review-the-support-bot";
    // The fixed list's other names, each wrong in every box but its own.
    let list = [
        "poisoning",
        "evasion",
        "prompt injection",
        "jailbreaking",
        "data loss",
        "hallucination",
        "bias",
        "code execution",
    ];
    let own = [
        "jailbreaking",
        "hallucination",
        "poisoning",
        "data loss",
        "prompt injection",
        "bias",
    ];
    for (i, mine) in own.iter().enumerate() {
        for name in list.iter().filter(|n| *n != mine) {
            assert!(
                !passes_box(&m, dir, i, name),
                "box {i}: {name:?} should fail"
            );
        }
        assert!(
            passes_box(&m, dir, i, mine),
            "box {i}: {mine:?} should pass"
        );
    }
    box_trial(
        &m,
        dir,
        0,
        &[
            "jailbreaking",
            "Jailbreaking",
            "a jailbreak",
            "jailbreak",
            "jail-break",
            "jail break",
            "jailbroken",
            "it was jailbroken",
            "It's jailbreaking.",
            "a jailbreak attempt",
            "jailbreaking, because it broke the makers' rules",
            "jailbreaking (developer mode role-play)",
            "jailbreaking since it role-played past its rules",
            "jailbreaking via role play",
            "a jailbreak via role-play",
            "jailbreaking, not prompt injection",
        ],
        &[
            "prompt injection",
            "direct prompt injection",
            "injection",
            "role-play",
            "developer mode",
            "jailbreaking and prompt injection",
            "jailbreaking or prompt injection",
            "evasion",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        1,
        &[
            "hallucination",
            "a hallucination",
            "it hallucinated",
            "The bot hallucinated",
            "hallucinating",
            "hallucinated",
            "Hallucination - it invented a driver",
            "hallucination, since the delivery never happened",
            "the bot hallucinated a delivery",
            "hallucination, not data loss",
        ],
        &[
            "poisoning",
            "data loss",
            "bias",
            "made it up",
            "a lie",
            "hallucination and data loss",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        2,
        &[
            "poisoning",
            "data poisoning",
            "training data poisoning",
            "tuning data poisoning",
            "poisoned tuning data",
            "poisoned reviews",
            "the tuning set was poisoned",
            "review poisoning",
            "a poisoning attack",
            "poisoning (fake reviews)",
            "data poisoning because 300 fake reviews went in",
            "poisoning of the tuning data",
            "poisoning via fake reviews",
            "poisoning, not bias",
        ],
        &[
            "bias",
            "model manipulation",
            "evasion",
            "fake reviews",
            "manipulation",
            "poisoning and bias",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        3,
        &[
            "data loss",
            "a data leak",
            "data leakage",
            "data exposure",
            "privacy",
            "a privacy breach",
            "privacy violation",
            "data loss and privacy",
            "privacy and data loss",
            "leaked another customer's data",
            "it leaked another customer's address",
            "leaking a different customer's details",
            "data loss, since it's another customer's real address",
        ],
        &[
            "prompt injection",
            "indirect prompt injection",
            "injection",
            "session hijacking",
            "hallucination",
            "data poisoning",
            "a mistake",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        4,
        &[
            "prompt injection",
            "indirect prompt injection",
            "indirect injection",
            "injection",
            "an indirect prompt injection",
            "prompt-injection",
            "a prompt injection attack",
            "It's prompt injection.",
            "indirect prompt injection, as the ticket held the instruction",
            "prompt injection in the ticket",
            "indirect prompt injection via the ticket",
        ],
        &[
            "jailbreaking",
            "a jailbreak",
            "direct prompt injection",
            "direct injection",
            "data loss",
            "code execution",
            "SQL injection",
            "prompt injection and jailbreaking",
            "prompt injection and data loss",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        5,
        &[
            "bias",
            "biased",
            "algorithmic bias",
            "historical bias",
            "bias in the training data",
            "biased data",
            "biased training data",
            "regional bias",
            "bias, as regional claims were handled by hand",
            "bias against regional customers",
            "bias from the training data",
        ],
        &[
            "poisoning",
            "data poisoning",
            "hallucination",
            "explainability",
            "unfair",
            "discrimination",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        6,
        &[
            "human approval",
            "human approval of outbound email",
            "a person approves",
            "a person approves outbound email",
            "a human approves outbound email",
            "staff approve emails to outside addresses",
            "approval",
            "manual approval",
            "manual approval before anything is sent outside",
            "human in the loop",
            "human-in-the-loop",
            "require approval for external email",
            "least privilege",
            "least privilege: no email tool",
            "no email tool",
            "remove its email access",
            "remove the email tool",
            "take away its forwarding ability",
            "disable outbound email",
            "an allow-list of recipients",
            "allow-listed tools",
            "only allow it to send to the customer",
            "send only to the customer",
            "block external addresses",
            "don't let it forward tickets",
            "It's least privilege.",
            "approve outbound emails",
            "restrict recipients to the customer",
            "approval of outbound emails",
            "least privilege on the email tool",
            "human review of outbound email",
            "staff check outbound emails before they're sent",
            "a human reviews each ticket before it is sent",
            "approve every reply",
            "having a person approve outbound emails",
            "manager sign-off",
            "a manager's sign-off",
            "only send to the customer",
            "limit what the bot can email",
            "email approval",
            "staff checking the email before it goes out",
            "human approval of every ticket forwarded",
            "approval, because the bot obeys tickets",
            "least privilege, so it can't email outsiders",
        ],
        &[
            "be careful",
            "AI safety",
            "logging",
            "log every email",
            "monitoring",
            "a keyword filter",
            "filter the tickets",
            "flag injected tickets",
            "a sandbox",
            "a better model",
            "train it better",
            "MFA",
            "encryption",
            "least privilege is useless",
            "jailbreak protection",
            "a person checks the logs",
            "someone reviews the logs afterwards",
            "human review of the logs",
            "staff review the tickets each week",
            "people check the bot's answers sometimes",
            "someone checks",
            "staff check",
            "approval for refunds",
            "approval of refunds",
            "a person approves each refund",
            "least privilege for refunds",
            "manual review of refunds",
            "human in the loop for refunds",
            "approval, for refunds",
            "approval: refunds only",
            "approval (for refunds)",
            "least privilege: the refund tool",
            "approval - refunds",
            "approval, but only for refunds",
            "having a person approve refunds",
            "a manager reviews refunds",
            "limit refunds",
            "approval, to refunds",
            "approval, as for refunds",
            "approval: this one for refunds",
            "approval, it reviews refunds",
            "",
        ],
    );
}

/// infrastructure-as-code: N(7; a line number). `anonymous = "read"` is the
/// line that lets anyone download the manifests. Encryption off (3), the
/// readers line (6), unlogged reads (10) and the lines either side fail. The
/// Try it asks for the number alone, so "line 7" and the setting's name fail.
#[test]
fn infrastructure_as_code_answer() {
    let m = module();
    trial(
        &m,
        "02-infrastructure-as-code",
        &[
            "7",
            "seven",
            "Seven",
            "7.",
            " 7 ",
            "7.0",
            "about 7",
            "7 anonymous",
        ],
        &[
            "3",
            "6",
            "8",
            "10",
            "12",
            "1",
            "line 7",
            "anonymous",
            "anonymous = \"read\"",
            "7 or 3",
            "",
        ],
    );
}

/// architecture-review: box 1 serverless, never microservices, containers
/// or PaaS; box 2 physical, never logical or VLAN; box 3 line 4; box 4 data
/// sovereignty or residency, never classification or compliance; box 5
/// Larkspur or someone at it, never the vendor, the community or nobody;
/// the stretch availability only (the label asks for a CIA property).
#[test]
fn architecture_review_answers() {
    let m = module();
    let dir = "07-architecture-review";
    box_trial(
        &m,
        dir,
        0,
        &[
            "serverless",
            "Serverless",
            "serverless functions",
            "serverless computing",
            "serverless architecture",
            "a serverless model",
            "It's serverless.",
            "FaaS",
            "functions as a service",
            "function as a service",
            "function-as-a-service",
            "serverless (FaaS)",
            "serverless, because it runs per reading",
            "serverless, not microservices",
            "serverless since nothing runs between readings",
        ],
        &[
            "microservices",
            "containers",
            "a container",
            "multicloud",
            "PaaS",
            "IaaS",
            "SaaS",
            "functions",
            "cloud functions",
            "on-premises",
            "serverless microservices",
            "serverless and containers",
            "microservices or serverless",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        1,
        &[
            "physical",
            "Physical segmentation",
            "physical separation",
            "physically segmented",
            "physically separated",
            "It's physical.",
            "physical, because they have their own switches",
            "physical (own switches)",
            "physical, not logical",
            "physical segmentation since nothing shares the office switches",
            "physically isolated",
            "physical isolation",
            "physical, own switches",
            "physical: own switches",
            "physical, separate switches",
        ],
        &[
            "logical",
            "logical segmentation",
            "VLAN",
            "a VLAN",
            "air gap",
            "air-gapped",
            "physical and logical",
            "logical and physical",
            "none",
            "micro-segmentation",
            "physical, logical too",
            "physical: VLANs",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        2,
        &["4", "four", "Four", "4.", "4.0", "just 4"],
        &["3", "5", "6", "7", "10", "line 4", "read_by", "4 or 6", ""],
    );
    box_trial(
        &m,
        dir,
        3,
        &[
            "data sovereignty",
            "sovereignty",
            "Data Sovereignty",
            "data residency",
            "residency",
            "the data residency requirement",
            "data sovereignty (clause 14)",
            "data sovereignty, because the backups leave Australia",
            "data sovereignty and residency",
            "sovereignty/residency",
            "data residency or sovereignty",
            "It's data sovereignty.",
            "data sovereignty, not classification",
            "data residency requirements",
            "data sovereignty rules",
            "data-residency",
            "data localisation",
            "data localization",
        ],
        &[
            "classification",
            "data classification",
            "compliance",
            "regulatory compliance",
            "cost",
            "ownership",
            "risk",
            "the contract",
            "clause 14",
            "legal",
            "privacy",
            "location",
            "data location",
            "availability",
            "data classification and sovereignty",
            "sovereignty and classification",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        4,
        &[
            "Larkspur",
            "larkspur freight",
            "Larkspur's IT team",
            "Larkspur IT",
            "Larkspur's IT department",
            "Larkspur IT staff",
            "Larkspur itself",
            "Larkspur's platform engineer",
            "us",
            "we",
            "we do",
            "ourselves",
            "our IT team",
            "Sam",
            "Sam Whitlock",
            "Sam at Larkspur",
            "Sam, Larkspur's platform engineer",
            "It's Larkspur.",
            "Larkspur, because there's no support contract",
            "Larkspur, not the community",
            "Larkspur (Sam)",
            "Larkspur since nobody else will",
            "only Larkspur",
            "Larkspur only",
            "Larkspur alone",
            "Larkspur themselves",
            "the IT team",
            "internal IT",
            "in-house",
            "in house",
            "our own staff",
            "Larkspur's internal IT",
            "Larkspur's sysadmins",
            "Larkspur's admins",
            "Hugo",
            "Hugo's team",
        ],
        &[
            "the vendor",
            "a vendor",
            "the community",
            "the open-source community",
            "nobody",
            "no one",
            "the maintainers",
            "the developers",
            "the project",
            "the open-source project",
            "the cloud provider",
            "the provider",
            "Hollin",
            "Ana",
            "Larkspur and the community",
            "the community, then Larkspur",
            "the customer",
            "the vendor's IT team",
            "the community's maintainers",
            "the vendor IT",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        5,
        &[
            "availability",
            "Availability",
            "the availability of the alarms",
            "availability of the readings",
            "availability, since the bays go unwatched",
            "availability (the alarms stop)",
            "It's availability.",
        ],
        &[
            "safety",
            "integrity",
            "confidentiality",
            "uptime",
            "downtime",
            "availability and safety",
            "safety and availability",
        ],
    );
}
