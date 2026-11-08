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
        ("01-device-placement", &["d", "b"]),
        ("02-zero-trust-architecture", &["a", "c"]),
        ("03-tunnels", &["c", "d"]),
        ("04-secure-management-and-transfer", &["b", "a", "b"]),
        ("05-security-service-edge", &["d", "c"]),
        ("06-service-account-management", &["a", "b"]),
        ("07-failure-modes", &["c", "d"]),
        ("01-data-types-and-states", &["b", "d", "a"]),
        ("02-classification-schemes", &["c", "a"]),
        ("03-tokenisation-and-deidentification", &["c", "b", "d"]),
        ("05-data-roles", &["a", "d"]),
        ("06-data-handling", &["b", "c"]),
        ("07-data-life-cycle-and-compliance", &["d", "a"]),
        ("01-recovery-sites", &["b", "d", "a"]),
        ("02-redundancy", &["c", "a", "d"]),
        ("03-power", &["a", "c", "b"]),
        ("06-resilience-testing", &["d", "b", "c"]),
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
    // d 2. Securing the architecture has fifteen: a 3, b 4, c 4, d 4.
    // Protecting data has fourteen: a 4, b 3, c 3, d 4. Resilience and
    // recovery has twelve: three of each. The part is even.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 17),
            ("b".to_string(), 17),
            ("c".to_string(), 17),
            ("d".to_string(), 17)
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
    assert_eq!(seen, 68);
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
    assert_eq!(per_chapter.len(), 6);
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

/// shadowed-rules: N(6). Rule 2 covers it; rule 8 overlaps rule 6 but
/// matches guest and mgmt traffic; rule 9 has a different source from rule
/// 4; the rules either side and the final deny fail. The Try it asks for the
/// number alone, so "rule 6" fails.
#[test]
fn shadowed_rules_answer() {
    let m = module();
    trial(
        &m,
        "08-shadowed-rules",
        &["6", "six", "Six", "6.", " 6 ", "6.0", "just 6"],
        &[
            "2", "8", "9", "5", "7", "10", "4", "1", "rule 6", "6 or 8", "2 and 6", "",
        ],
    );
}

/// secure-the-depot-network: box 1 rule 9 (never 4 or 7, which cover it, 3,
/// which overlaps, or 10, the other direction); box 2 out-of-band, never a
/// VLAN, a bare "the management network" (VLAN 50 is one), SSH or a jump
/// server, though a management network said to be separate passes, and the
/// hint asks for that; box 3 fail-open, never closed, fail-secure or
/// fail-safe (a lock's word); box 4 ZTNA, never SSE or SASE alone (the box
/// asks for the part), a VPN, a CASB or a gateway; box 5 SFTP or FTPS,
/// never FTP, TLS, HTTPS, SSH or SCP; box 6 device health, never the
/// inventory (which passed), a bare "the device", password, MFA or
/// location; the stretch one flaw opening both layers, never attacks,
/// hackers or malware.
#[test]
fn secure_the_depot_network_answers() {
    let m = module();
    let dir = "09-secure-the-depot-network";
    let CheckSpec::Answers { items } = &lesson(&m, dir).check else {
        panic!("{dir} isn't an answers lesson");
    };
    let hint = items[1].hint.as_deref().unwrap_or("");
    assert!(
        hint.contains("Say what makes it separate"),
        "box 2's hint asks what makes the network separate: {hint:?}"
    );
    box_trial(
        &m,
        dir,
        0,
        &["9", "nine", "Nine", "9.", "9.0", "just 9"],
        &[
            "4", "7", "3", "10", "8", "11", "12", "1", "rule 9", "9 or 4", "4 and 9", "",
        ],
    );
    box_trial(
        &m,
        dir,
        1,
        &[
            "out-of-band",
            "Out of band",
            "out-of-band management",
            "an out-of-band network",
            "out of band management network",
            "on an out-of-band network",
            "OOB",
            "OOB management",
            "a separate management network",
            "separate management network",
            "a dedicated management network",
            "on a separate network",
            "a separate network for management",
            "its own management network",
            "a console server",
            "out-of-band, because VLAN 50 shares the switches",
            "out-of-band (a separate network)",
            "It's out-of-band.",
            "out-of-band, not VLAN 50",
            "out-of-band via console servers",
            "separate switches",
            "on their own switches",
            "own management switches",
            "a management network on separate switches",
            "a separate management network, own switches",
            "a separate physical network",
            "a separate management LAN",
            "the switches' console ports",
            "serial console",
            "OOBM",
            "an air-gapped management network",
            "console ports",
            "dedicated management switches",
            "physically separate network",
            "a management network with its own switches",
            "a management network that is physically separate",
            "a management network that's physically separate",
            "a management network that’s separate",
            "a management network of its own",
            "the management network with their own cabling",
            "a management LAN on its own hardware",
            "a management network that is separate",
            "a management network of its own, not VLAN 50",
        ],
        &[
            "VLAN",
            "a VLAN",
            "management VLAN",
            "a separate management VLAN",
            "VLAN 50",
            "a separate VLAN",
            "in-band",
            "SSH",
            "jump server",
            "a jump server",
            "behind the jump host",
            "the office network",
            "on the office VLAN",
            "management vlan",
            "the DMZ",
            "a separate management VLAN on the same switches",
            "out-of-band or a VLAN",
            "in band management",
            "the management network",
            "management network",
            "management LAN",
            "the management network (VLAN 50)",
            "the management network with VLAN 50",
            "management network, VLAN 50",
            "a management network",
            "a management network, VLAN 50",
            "management network of VLAN 50",
            "a management network with VLAN 50",
            "separate VLANs on the same switches",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        2,
        &[
            "fail-open",
            "fail open",
            "Fail-open.",
            "fails open",
            "failing open",
            "open",
            "open mode",
            "fail-open mode",
            "it should fail open",
            "it fails open",
            "the IPS should fail open",
            "fail-open, so the alarms still get through",
            "fail open because the alarms must reach the duty phone",
            "open, not closed",
            "fail-open (traffic keeps flowing)",
            "It's fail-open",
            "it should be fail-open",
            "should fail open",
            "set it to fail open",
            "it should be set to fail open",
            "failopen",
        ],
        &[
            "fail-closed",
            "fail closed",
            "closed",
            "fail-secure",
            "fail secure",
            "fail-safe",
            "fail safe",
            "fails safe",
            "open or closed",
            "fail-open or fail-closed",
            "safe",
            "secure",
            "fail-closed, safety first",
            "it should be fail-safe",
            "set it to fail closed",
            "should be closed",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        3,
        &[
            "ZTNA",
            "ztna",
            "zero trust network access",
            "Zero-trust network access",
            "ZTNA (zero trust network access)",
            "zero trust network access (ZTNA)",
            "ZTNA, part of SSE",
            "ZTNA, part of the SSE service",
            "ZTNA from the SSE",
            "the SSE's ZTNA",
            "It's ZTNA.",
            "ZTNA, because it gives one app only",
            "ZTNA, not a VPN",
            "the ZTNA part",
            "the ZTNA component",
            "ZTNA service",
            "ZTNA gateway",
            "ZTNA instead of the VPN",
        ],
        &[
            "SSE",
            "security service edge",
            "SASE",
            "VPN",
            "a VPN",
            "remote access VPN",
            "remote-access VPN",
            "CASB",
            "SWG",
            "secure web gateway",
            "zero trust",
            "a full-tunnel VPN",
            "ZTNA or VPN",
            "SSE or ZTNA",
            "ZTNA and CASB",
            "the SSE part",
            "the VPN instead of ZTNA",
            "CASB component",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        4,
        &[
            "SFTP",
            "sftp",
            "FTPS",
            "ftps",
            "SFTP or FTPS",
            "FTPS or SFTP",
            "SFTP/FTPS",
            "either SFTP or FTPS",
            "SFTP over SSH",
            "FTPS over TLS",
            "SSH file transfer protocol",
            "FTP over TLS",
            "FTP with TLS",
            "SFTP (over SSH)",
            "It's SFTP.",
            "SFTP, because the supplier can do SSH",
            "FTPS, since it can check a certificate",
            "FTP Secure",
            "explicit FTPS",
            "FTP-over-TLS",
            "Secure File Transfer Protocol",
            "implicit FTPS",
        ],
        &[
            "FTP",
            "TLS",
            "HTTPS",
            "SCP",
            "SSH",
            "FTP over a VPN",
            "FTP through a VPN",
            "secure FTP",
            "email",
            "SFTP or FTP",
            "FTP or SFTP",
            "TFTP",
            "secure file transfer",
            "FTP over VPN",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        5,
        &[
            "device health",
            "Device health",
            "the device's health",
            "device posture",
            "the tablet's health",
            "her tablet's health",
            "health of the device",
            "health",
            "device health check",
            "missing updates",
            "updates",
            "patches",
            "patch level",
            "unpatched",
            "out of date",
            "the device's patch level",
            "device health, because it was missing updates",
            "It's device health.",
            "device health (missing updates)",
            "whether the tablet is up to date",
            "device management: health",
            "device management health",
            "outdated",
            "outdated software",
            "not patched",
            "not up to date",
            "lack of updates",
            "no updates",
            "software updates",
            "security updates",
            "patching",
            "update status",
        ],
        &[
            "device inventory",
            "inventory",
            "the inventory",
            "password",
            "her password",
            "MFA",
            "location",
            "user authentication",
            "application access control",
            "the app",
            "the device",
            "device",
            "the user",
            "Joy",
            "MFA and device health",
            "encryption",
            "device management",
            "management",
            "device health and inventory",
            "no MFA",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        6,
        &[
            "a single flaw",
            "one flaw",
            "a single vulnerability",
            "one vulnerability",
            "a common flaw",
            "a shared flaw",
            "the same flaw",
            "one bug",
            "a vendor flaw",
            "a maker's flaw",
            "a firmware flaw",
            "a flaw in one maker's firmware",
            "a flaw shared by both firewalls",
            "the same vulnerability in both",
            "one flaw opening both layers",
            "a single zero-day",
            "a single flaw, because one maker would put both layers at risk",
            "It's one flaw.",
            "a zero-day in one maker's firmware",
            "a vendor-specific vulnerability",
            "a single firmware vulnerability",
            "vendor vulnerabilities",
            "a flaw that opens both",
            "common-mode failure",
            "one firmware flaw",
        ],
        &[
            "attacks",
            "hackers",
            "malware",
            "a single point of failure",
            "one attack",
            "vendor lock-in",
            "outages",
            "viruses",
            "flaws",
            "a flaw",
            "bugs",
            "vendor",
            "common attacks",
        ],
    );
}

/// protect-the-pharma-data: box 1 in use (a bare "use" too), never at rest,
/// in transit or "in memory" (where, not the state's name); box 2
/// tokenisation, never masking, hashing, encryption or pseudonymisation; box
/// 3 subprocessor, never processor; box 4 controller, never owner or
/// processor; box 5 the masked number, seven stars and 549 with or without a
/// space, never eight or six stars, other digits or the number itself; box 6
/// health, never personal, PII or legal; the stretch disposal, never
/// retention or archiving.
#[test]
fn protect_the_pharma_data_answers() {
    let m = module();
    let dir = "08-protect-the-pharma-data";
    box_trial(
        &m,
        dir,
        0,
        &[
            "in use",
            "In use",
            "data in use",
            "in-use",
            "use",
            "It's in use.",
            "in use, because the report decrypts them into memory",
            "in use (in memory)",
            "in use, not at rest",
            "the in-use state",
            "in use data",
        ],
        &[
            "at rest",
            "in transit",
            "in memory",
            "being processed",
            "processing",
            "memory",
            "in use or at rest",
            "at rest, in use",
            "in use and at rest",
            "data at rest",
            "used",
            "in RAM",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        1,
        &[
            "tokenisation",
            "Tokenization",
            "tokenising",
            "tokens",
            "token",
            "tokenised",
            "data tokenisation",
            "tokenisation with a vault",
            "tokenisation, because the payment provider's vault swaps them back",
            "It's tokenisation.",
            "tokenisation (a vault maps them back)",
            "token vault",
            "tokenization via the payment provider",
            "tokenised stand-ins",
            "random tokens",
            "tokenized data",
            "vaulted tokenisation",
            "tokenisation, with random values",
        ],
        &[
            "masking",
            "hashing",
            "encryption",
            "pseudonymisation",
            "pseudonymization",
            "obfuscation",
            "de-identification",
            "data transpose",
            "tokenisation or encryption",
            "a vault",
            "masking with tokens",
            "encryption with a vault",
            "hashing, like tokens",
            "random values",
            "random stand-ins",
            "vaulted encryption",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        2,
        &[
            "subprocessor",
            "a subprocessor",
            "sub-processor",
            "sub processor",
            "a sub-processor",
            "data subprocessor",
            "the subprocessor",
            "Subprocessor.",
            "It's a subprocessor",
            "subprocessor for the payroll provider",
            "a subprocessor of the provider",
            "the payroll provider's subprocessor",
            "subprocessor, because the provider chose it",
            "subprocessor (Larkspur has no contract with it)",
            "a sub-processor under the payroll provider",
            "a sub-processor, hired by the provider",
            "subprocessor, brought in by the payroll provider",
            "a subprocessor, chosen by the provider",
        ],
        &[
            "processor",
            "a processor",
            "data processor",
            "the processor",
            "custodian",
            "data custodian",
            "controller",
            "owner",
            "processor and subprocessor",
            "subprocessor or processor",
            "host",
            "hosting provider",
            "third party",
            "a processor of Larkspur's data",
            "subcontractor",
            "subprocessing",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        3,
        &[
            "controller",
            "the controller",
            "data controller",
            "the data controller",
            "a controller",
            "Controller.",
            "It's the data controller",
            "controller for the pay data",
            "controller of the staff pay data",
            "controller, because it decides why",
            "data controller (it decides what is kept and why)",
            "controller, not processor",
        ],
        &[
            "owner",
            "data owner",
            "the data owner",
            "processor",
            "data processor",
            "joint controller",
            "controller and owner",
            "owner and controller",
            "controller or owner",
            "custodian",
            "steward",
            "subprocessor",
            "co-controller",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        4,
        &[
            "*******549",
            "******* 549",
            "*******  549",
            "`*******549`",
            "'*******549'",
            "\"*******549\"",
            "It's *******549",
            "*******549, since the spaces are dropped",
            "*******549.",
            "*******549 (spaces dropped)",
        ],
        &[
            "********549",
            "******549",
            "*******548",
            "*******945",
            "0491 572 549",
            "0491572549",
            "**** *** 549",
            "****572549",
            "*******0549",
            "549",
            "*******",
            "****** *549",
            "0491 *** 549",
            "*******49",
            "XXXXXXX549",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        5,
        &[
            "health",
            "Health data",
            "health information",
            "medical",
            "medical data",
            "medical information",
            "medical records",
            "health records",
            "PHI",
            "protected health information",
            "patient health information",
            "health-related",
            "health data, because it shows the medicine",
            "It's health data.",
            "health data (the medicine)",
            "the health category",
            "the patient's health data",
            "sensitive health information",
            "patients' health information",
        ],
        &[
            "personal",
            "personal information",
            "PII",
            "legal",
            "legal data",
            "financial",
            "health and personal",
            "personal and health",
            "personal health",
            "sensitive",
            "special category",
            "intellectual property",
            "health or personal",
            "sensitive personal information",
            "sensitive data",
            "prescription",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        6,
        &[
            "disposal",
            "Disposal",
            "destruction",
            "deletion",
            "disposing",
            "secure disposal",
            "the disposal stage",
            "disposal phase",
            "sanitisation",
            "erasure",
            "destroyed",
            "deleted",
            "disposed of",
            "disposal, as the 90 days ran out in October",
            "It's disposal.",
            "data disposal",
            "destroy",
            "destroy it",
            "dispose of it",
            "delete the copy",
        ],
        &[
            "retention",
            "archiving",
            "archive",
            "archived",
            "retention and disposal",
            "disposal or retention",
            "kept",
            "distribution",
            "management",
            "creation",
            "retention, then disposal",
            "data retention",
            "retain it",
            "data archiving",
            "storage",
            "",
        ],
    );
}

/// backup-types: N(2). Sunday's full and Wednesday night's differential.
/// The near misses fail: one set too few or too many, the incremental count
/// (4), and Thursday night's backup, which never ran (5).
#[test]
fn backup_types_answer() {
    let m = module();
    trial(
        &m,
        "04-backup-types",
        &[
            "2",
            "two",
            "Two",
            "2 sets",
            "2.",
            " 2 ",
            "2.0",
            "just 2",
            "2 backup sets",
        ],
        &[
            "1",
            "3",
            "4",
            "5",
            "0",
            "6",
            "2 or 3",
            "full and differential",
            "",
        ],
    );
}

/// incremental-restore: N(4). Failure on Saturday morning with Thursday
/// night's incremental unreadable: Sunday's full and the Monday, Tuesday and
/// Wednesday incrementals, where the chain stops. Skipping the bad set and
/// applying Friday's (5), every night as if Thursday's could be read (6),
/// Saturday night's (7), one too few and the differential count fail.
#[test]
fn incremental_restore_answer() {
    let m = module();
    trial(
        &m,
        "05-incremental-restore",
        &[
            "4",
            "four",
            "Four",
            "4 sets",
            "4.",
            "4.0",
            "about 4",
            "4 backup sets",
        ],
        &["5", "6", "7", "3", "2", "1", "0", "3 or 4", "4 and 5", ""],
    );
}

/// mtbf-and-mttr: N(500 hours). Fleet hours (40 x 50 = 2,000) over 4
/// failures. One scanner's hours (12.5), the division swapped (0.002), the
/// undivided hours, scanners over failures (10) and hours times failures
/// fail.
#[test]
fn mtbf_and_mttr_answer() {
    let m = module();
    trial(
        &m,
        "07-mtbf-and-mttr",
        &[
            "500",
            "500 hours",
            "500h",
            "500 hrs",
            "five hundred",
            "500.0",
            "about 500",
            "500.",
        ],
        &[
            "12.5", "0.002", "2000", "2,000", "10", "8000", "50", "200", "125", "5000", "",
        ],
    );
}

/// availability-maths: N(96.2), a percentage to one decimal place. 500 ÷
/// 520 = 0.961538…. The shortcut 1 - MTTR / MTBF, or 0.96 rounded early
/// (96.0, 96), truncation (96.1), too many places (96.15, 96.1538, 96.154:
/// `number` takes the value exactly, so they fail), the fraction, the
/// downtime, the upside-down division and other chapter answers fail.
#[test]
fn availability_maths_answer() {
    let m = module();
    trial(
        &m,
        "08-availability-maths",
        &[
            "96.2",
            "96.2%",
            "96.2 %",
            "96.20",
            "about 96.2",
            "96.2 percent",
        ],
        &[
            "96.0", "96", "96.1", "96.15", "96.1538", "96.154", "0.962", "0.96", "3.8", "104.0",
            "99.0", "97.1", "",
        ],
    );
}

/// recovery-plan: box 1 hot (a hot standby site too; never warm, cold, a
/// bare hot standby or "hot or
/// warm"); box 2 5 sets (never 4, 6 or the differential count 2); box 3
/// 400 hours (never one server's 133.3 or the swapped division); box 4 12
/// hours (never the total or the middle repair); box 5 ransomware or what it
/// would do to the backups (never malware, hackers or attackers alone, a
/// bare "encryption", hardware failure, fire or theft); box 6 a generator,
/// alone or with a UPS bridging its start (never a UPS alone, batteries, a
/// redundant power supply or "a generator or a UPS"); the stretch 97.1
/// (never 97.0, the shortcut 1 - MTTR / MTBF, the unrounded value or the
/// fraction). Each box's number differs from every lesson's answer.
#[test]
fn recovery_plan_answers() {
    let m = module();
    let dir = "09-recovery-plan";
    box_trial(
        &m,
        dir,
        0,
        &[
            "hot",
            "Hot",
            "hot site",
            "a hot site",
            "It's a hot site.",
            "hot, because the RTO is 30 minutes",
            "a hot site in Melbourne",
            "hot site (running in minutes)",
            "hot, not warm",
            "hot recovery site",
            "hot DR site",
            "the hot site",
            "hot standby site",
            "a hot standby site",
            "hot-site",
            "hot site to meet the RTO",
            "hot site for a 30 minute RTO",
            "hot site given the 30 minute RTO",
            "hot site at Melbourne",
            "hot site, 30 minute RTO",
            "hot site: running in minutes",
            "hot - RTO is 30 minutes",
        ],
        &[
            "warm",
            "cold",
            "warm site",
            "a warm site",
            "cold site",
            "hot standby",
            "a hot standby",
            "hot standby server",
            "warm site to meet the RTO",
            "hot or warm",
            "hot and warm",
            "warm, not hot",
            "multicloud",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        1,
        &["5", "five", "5 sets", "5 backup sets", "5.0", "5."],
        &["4", "6", "2", "1", "3", "4 or 5", ""],
    );
    box_trial(
        &m,
        dir,
        2,
        &["400", "400 hours", "400h", "four hundred", "about 400"],
        &[
            "133.3", "133", "2400", "2,400", "0.0025", "4800", "800", "300", "500", "",
        ],
    );
    box_trial(
        &m,
        dir,
        3,
        &["12", "12 hours", "twelve", "12h", "12.0"],
        &["36", "13", "14", "9", "3", "4", "12.5", ""],
    );
    box_trial(
        &m,
        dir,
        4,
        &[
            "ransomware",
            "Ransomware",
            "It's ransomware.",
            "ransomware, because it can't change them",
            "ransomware attacks",
            "ransomware encrypting them",
            "ransomware deleting or encrypting them",
            "deletion",
            "accidental deletion",
            "being deleted",
            "tampering",
            "tampering by an insider",
            "being tampered with",
            "being changed",
            "being changed or deleted",
            "changes",
            "unauthorised changes",
            "changes to them",
            "modification",
            "alteration",
            "being encrypted",
            "encryption by ransomware",
            "deletion and tampering",
            "deletion or encryption",
            "deletion, tampering and ransomware",
            "deletion/encryption",
            "attackers deleting them",
            "an attacker deleting the backups",
            "malware deleting them",
            "a rogue admin deleting them",
            "deletion by a rogue admin",
            "someone deleting them",
            "deletion, even by admins",
            "deletion even by admins",
            "being deleted, even by an administrator",
            "changes or deletion, even by admins",
            "ransomware or an attacker with stolen admin rights",
            "ransomware or an attacker",
            "ransomware or hackers",
            "ransomware and insiders",
            "ransomware or rogue admins",
            "deleted or changed",
            "changed or deleted",
            "encrypted by ransomware",
            "encryption or deletion by ransomware",
            "deletion or encryption by ransomware",
            "deletions",
            "being changed or deleted for 30 days",
        ],
        &[
            "malware",
            "hackers",
            "attackers",
            "insiders",
            "viruses",
            "encryption",
            "hardware failure",
            "fire",
            "flood",
            "theft",
            "disk failure",
            "corruption",
            "data loss",
            "outages",
            "a power cut",
            "malware and fire",
            "deletion and fire",
            "ransomware or fire",
            "fire, deletion",
            "an attacker with stolen admin rights",
            "attackers or fire",
            "an attacker",
            "even by admins",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        5,
        &[
            "generator",
            "a generator",
            "Generator",
            "It's a generator.",
            "a backup generator",
            "a standby generator",
            "diesel generator",
            "power generator",
            "generators",
            "a generator set",
            "genset",
            "a generator (diesel)",
            "generator, because a UPS only lasts minutes",
            "a UPS and a generator",
            "UPS and generator",
            "generator and UPS",
            "a generator with a UPS",
            "a generator, with a UPS for the gap",
            "a generator plus a UPS to cover the start",
            "a generator backed by a UPS",
            "UPS then generator",
            "a UPS bridging to a generator",
            "UPS + generator",
            "a UPS for the gap and a generator",
            "a UPS bridging the gap until the generator starts",
            "UPS and a generator for 8 hours",
            "a generator: UPS batteries only last minutes",
            "generator - 8 hours is too long for a UPS",
            "a generator for eight hours",
        ],
        &[
            "UPS",
            "a UPS",
            "uninterruptible power supply",
            "a bigger UPS",
            "a UPS for eight hours",
            "a UPS, because it is instant",
            "a UPS, not a generator",
            "battery",
            "batteries",
            "redundant power supply",
            "a redundant power supply",
            "RPS",
            "surge protector",
            "solar",
            "solar panels and batteries",
            "a generator or a UPS",
            "UPS or generator",
            "a UPS for the gap",
            "a UPS, 8 hours",
            "",
        ],
    );
    box_trial(
        &m,
        dir,
        6,
        &[
            "97.1",
            "97.1%",
            "97.1 %",
            "97.10",
            "about 97.1",
            "97.1 percent",
        ],
        &[
            "97.0", "97", "97.09", "97.087", "0.971", "0.97", "99.0", "97.2", "3.0", "103.0",
        ],
    );
}
