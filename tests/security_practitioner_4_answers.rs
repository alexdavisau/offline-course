//! Security Practitioner, part 4's choice keys (course plan section 31, item
//! 8; AUTHORING section 13): each choice lesson's right letters, spread
//! evenly over a to d, the right option never the longest, and strictly the
//! shortest in at most a third of each chapter's items; every typed answer
//! and project box accepting its listed variants, a lead-in and a reason,
//! and rejecting the likely wrong answers, graded by the lesson's real
//! check; and the adventure played to every ending. Read from
//! `modules/security-practitioner-4`.

#[path = "support/sp_choice.rs"]
mod sp_choice;

use sp_choice::{box_trial, trial};
use trainer::module::Module;

fn module() -> Module {
    sp_choice::module("security-practitioner-4")
}

#[test]
fn part_4_choice_keys() {
    let m = module();
    let want: &[(&str, &[&str])] = &[
        ("01-ir-phases-in-depth", &["b", "c", "a"]),
        ("02-threat-hunting", &["d", "a", "c"]),
        ("03-negotiation-and-notification", &["c", "d", "b"]),
        ("04-order-of-volatility", &["a", "b", "d"]),
        ("05-chain-of-custody", &["d", "a", "c"]),
        ("07-system-images", &["b", "d", "a"]),
        ("08-investigation-sources", &["c", "b", "d"]),
        ("10-log-integrity", &["a", "c", "b"]),
        ("01-governance-documents", &["c", "a", "d"]),
        ("02-policies-to-know", &["b", "d", "a"]),
        ("03-risk-identification", &["a", "c", "b"]),
        ("04-qualitative-and-quantitative", &["d", "b", "c"]),
        ("07-bia-and-appetite", &["b", "a", "c"]),
        ("01-vendor-selection", &["d", "a", "c"]),
        ("02-agreement-types", &["b", "d", "a"]),
        ("04-vendor-monitoring", &["c", "b", "d"]),
        ("05-vendor-constraints", &["a", "d", "b"]),
        ("06-compliance-programme", &["c", "a", "d"]),
        ("07-privacy-rights", &["b", "c", "a"]),
        ("08-legal-hold-and-retention", &["d", "b", "c"]),
        ("01-audit-evidence", &["b", "d", "a"]),
        ("02-audit-scope-and-types", &["c", "a", "d"]),
        ("03-frameworks-by-scope", &["d", "b", "c"]),
        ("04-pen-test-environments", &["a", "c", "b"]),
        ("05-reconnaissance", &["c", "a", "d"]),
        ("06-functional-and-behavioural-tests", &["b", "d", "a"]),
        ("07-awareness-programme", &["a", "c", "b"]),
        ("03-scenario-questions", &["a", "b", "d", "c,d"]),
        (
            "06-round-one",
            &["b", "c", "a", "d", "c", "a", "b", "d", "a,c", "b"],
        ),
        (
            "07-round-two",
            &[
                "c,d", "a", "b", "d", "c", "a", "b,d", "c", "a", "c", "b", "d",
            ],
        ),
        (
            "08-round-three",
            &["d", "b", "c", "a", "d", "b,c", "a", "c", "b", "d"],
        ),
        ("09-after-you-pass", &["a"]),
        (
            "10-final-practice",
            &[
                "c", "a,d", "b", "d", "b,c", "a", "c", "b", "d", "a", "c", "d", "b", "a", "c",
                "b,d", "a", "d", "c", "b", "a",
            ],
        ),
    ];
    let counts = sp_choice::assert_choice_keys(&m, want);
    // Incidents and investigations has twenty-four items, six of each;
    // Governance and risk fifteen, four each of a to c and three of d;
    // Third parties and compliance twenty-one, five each of a to c and six
    // of d, which brings the part back to even; Audits, testing and
    // awareness twenty-one, six of a and five each of b to d; Ready for
    // the exam fifty-eight items (eight with two right options), sixteen
    // each of a and b and seventeen each of c and d, which brings the part
    // back to within one of even.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 37),
            ("b".to_string(), 36),
            ("c".to_string(), 37),
            ("d".to_string(), 37)
        ]
    );
}

/// Part 4's stricter length guard: the right option is never the longest,
/// nor tied for it, so some wrong option is always strictly longer.
#[test]
fn part_4_correct_option_is_never_the_longest() {
    sp_choice::assert_shorter_than_longest(&module(), 139);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either. Incidents and
/// investigations: 1 of 24; Governance and risk: 2 of 15; Third parties
/// and compliance: 1 of 21; Audits, testing and awareness: 1 of 21; Ready
/// for the exam: 9 of 58.
#[test]
fn part_4_correct_option_is_rarely_the_shortest() {
    sp_choice::assert_rarely_shortest(&module(), 5);
}

/// Ready for the exam's practice sets are each built to the same limit:
/// scenario-questions 1 of 4, round-one 2 of 10, round-two 2 of 12,
/// round-three 2 of 10, after-you-pass 0 of 1, final-practice 2 of 21.
#[test]
fn ready_for_the_exam_correct_option_is_rarely_the_shortest_per_set() {
    sp_choice::assert_rarely_shortest_per_lesson(&module(), "05-ready-for-the-exam", 6);
}

/// the-quiet-weekend's final question: the way in was vpn-bne, the depot's
/// unpatched VPN appliance, in the plan's forms and the story's. What the
/// attackers did once inside (ransomware), the other usual ways in, the
/// backups and head office's vpn-gw all fail.
#[test]
fn the_quiet_weekend_answer() {
    trial(
        &module(),
        "11-the-quiet-weekend",
        &[
            "the VPN appliance",
            "vpn appliance",
            "vpn",
            "the vpn",
            "an unpatched vpn appliance",
            "vpn gateway",
            "vpn-bne",
            "VPN-BNE",
            "the depot's VPN appliance",
            "the depot’s VPN appliance",
            "the depot VPN",
            "Brisbane's VPN",
            "the site-to-site VPN",
            "the Brisbane depot's unpatched VPN appliance",
            "an unpatched VPN",
            "through the VPN appliance",
            "via vpn-bne",
            "a flaw in the VPN appliance",
            "the VPN's sign-in flaw",
            "the depot's unpatched VPN appliance, vpn-bne",
            "The VPN appliance (vpn-bne)",
            "It's the VPN appliance, because it was never patched",
            "I think the VPN appliance.",
            "a VPN vulnerability",
            "the VPN firmware flaw",
            "unpatched firmware on vpn-bne",
            "vpn-bne, the depot's VPN appliance",
            "the unpatched VPN appliance at the depot",
            "the depot VPN's firmware",
            "vpn-bne's firmware",
            "firmware flaw in vpn-bne",
            "an exploit in the Brisbane VPN",
            "the VPN, not phishing",
            "vpn-bne, not vpn-gw",
            "vpn-bne, firmware 9.1",
        ],
        &[
            "phishing",
            "a phishing email",
            "rdp",
            "password spray",
            "the backups",
            "ransomware",
            "vpn-gw",
            "head office's vpn-gw",
            "the firewall",
            "sync-bne",
            "a stolen password",
            "remote desktop",
            "head office VPN",
            "the VPN at head office",
            "unpatched firmware on vpn-gw",
            "unpatched firmware",
            "a vulnerability",
            "vpn-bne, the head office VPN",
            "firmware flaw in vpn-gw",
            "an exploit in head office's VPN",
            "vpn-gw's firmware",
            "",
            "the VPN, not vpn-bne",
            "the VPN, not really",
            "vpn-bne, firmware on vpn-gw",
        ],
    );
}

/// incident-file, box 1: memory first, from Sam's list. The spool folder and
/// the queue database survive a crash; the switch port's settings, the
/// printers' logs and the backups are further down.
#[test]
fn incident_file_box_1() {
    box_trial(
        &module(),
        "12-incident-file",
        0,
        &[
            "memory",
            "RAM",
            "a memory dump",
            "memory dump",
            "volatile memory",
            "the contents of its RAM",
            "its memory",
            "Memory first",
            "It's memory, because it's lost at power-off",
            "memory, not the disk",
            "RAM, not the swap file",
        ],
        &[
            "the disk",
            "/tmp",
            "the swap file",
            "swap",
            "disk image",
            "the backup",
            "the collector's logs",
            "cpu registers",
            "the label spool folder",
            "the switch port's settings",
            "the printers' event logs",
            "the queue database file",
            "its archived backups",
            "memory, not RAM",
            "memory, not sure",
            "the disk, not memory",
        ],
    );
}

/// Box 2: recovery, or eradication and recovery. Eradication alone fails:
/// the gold-image rebuild already removed the cause.
#[test]
fn incident_file_box_2() {
    box_trial(
        &module(),
        "12-incident-file",
        1,
        &[
            "recovery",
            "Recovery.",
            "eradication and recovery",
            "eradication/recovery",
            "recover",
            "the recovery phase",
            "It's recovery, since the cause was already removed",
            "recovery, not eradication",
        ],
        &[
            "eradication",
            "eradication phase",
            "containment",
            "lessons learned",
            "post-incident",
            "preparation",
            "recovery, not recovery",
            "eradication, not recovery",
        ],
    );
}

/// Box 3: the hashes differ in the second line's second group, so no. A
/// reason after no is a closed set of fact forms (because or since, a line,
/// group or digits, a hash group, "it changed", "they differ"), so "no, it
/// matches" and "no, they're the same" fail.
#[test]
fn incident_file_box_3() {
    box_trial(
        &module(),
        "12-incident-file",
        2,
        &[
            "no",
            "No.",
            "nope",
            "No, the second line differs",
            "No because 51fb08c3 became 51fb80c3",
            "no - one group changed",
            "it doesn't match",
            "they don't match",
            "doesn't match",
            "not a match",
            "a mismatch",
            "they differ",
            "different",
            "It's changed",
            "no it doesn't",
            "no - 51fb08c3 vs 51fb80c3",
            "no it's different",
            "no it changed",
            "no, it changed",
            "no, they differ",
            "no, the hashes differ",
            "no, line 2 differs",
            "no, a hash group changed",
            "no (the second line differs)",
        ],
        &[
            "yes",
            "Yes.",
            "yes, it matches",
            "they match",
            "it matches",
            "match",
            "same",
            "no idea",
            "not sure",
            "I don't know",
            "yes - 51fb08c3",
            "yes it does",
            "no it's the same",
            "yes it changed",
            "no, it matches",
            "no, they match",
            "no, they're the same",
            "no, the hashes are the same",
            "no (they're the same)",
            "no, so it matches",
        ],
    );
}

/// Box 4: a staff member breaking the password policy is for HR.
#[test]
fn incident_file_box_4() {
    box_trial(
        &module(),
        "12-incident-file",
        3,
        &[
            "HR",
            "hr",
            "human resources",
            "the HR team",
            "HR department",
            "People and Culture",
            "It's HR, because it's staff conduct",
            "HR, not legal",
        ],
        &[
            "legal",
            "legal counsel",
            "accounts",
            "IT",
            "the police",
            "Tom",
            "management",
            "the insurer",
            "HR, not human resources",
            "legal, not HR",
        ],
    );
}

/// Box 5: 02:16:52, adm-bne signing in from vpn-bne's inside address. Lena
/// mistyping her own password at 01:47, the scheduled job at 02:05, and the
/// later events fail, and so does the VPN log's 02:14, which isn't on this
/// timeline.
#[test]
fn incident_file_box_5() {
    box_trial(
        &module(),
        "12-incident-file",
        4,
        &[
            "02:16:52",
            "2:16",
            "02:16",
            "02.16",
            "2:16:52 am",
            "02:16 am",
            "2026-10-17T02:16:52",
            "2026-10-17T02:16:52+11:00",
            "the adm-bne sign-in at 02:16:52",
            "Saturday 02:16",
            "17 October 2:16",
            "It's 02:16:52, because nobody signs in from the VPN appliance",
            "02:16:52 adm-bne sign-in",
            "02:16:52 adm-bne sign-in OK from 10.20.40.1",
            "adm-bne at 02:16:52",
            "the 02:16:52 sign-in",
            "02:16:52, the adm-bne sign-in",
            "02:16, not 01:47",
            "02:16:52, the sign-in from vpn-bne's address",
            "02:16:52, from 10.20.40.1",
        ],
        &[
            "01:47:12",
            "01:47",
            "1:47:20",
            "02:05",
            "02:05:00",
            "02:40",
            "02:40:02",
            "02:52:44",
            "02:14",
            "02:14:07",
            "01:00:12",
            "02:16:40",
            "2:17",
            "01:47:12 lmorris sign-in",
            "the 02:14 sign-in",
            "adm-bne at 02:40",
            "02:40:02 new process started",
            "the adm-bne sign-in",
            "02:16, not 02:16:52",
            "02:16:52, the 02:14 sign-in",
            "01:47, not 02:16",
        ],
    );
}

/// Box 6: the post-incident report, by its exam name.
#[test]
fn incident_file_box_6() {
    box_trial(
        &module(),
        "12-incident-file",
        5,
        &[
            "post-incident report",
            "PIR",
            "post incident report",
            "post-incident review",
            "the post-incident report",
            "It's the PIR",
            "Post-incident report (PIR)",
            "PIR, not lessons learned",
        ],
        &[
            "incident report",
            "lessons learned",
            "RCA",
            "root cause analysis",
            "after-action report",
            "the report",
            "post-mortem",
            "PIR, not the post-incident report",
            "lessons learned, not PIR",
        ],
    );
}

/// Stretch: the box asks for the scheme or its regulator, so the NDB scheme
/// and the OAIC both pass. GDPR, the Australian Signals Directorate (the
/// ransom payment report) and the Privacy Act (the law the scheme sits in)
/// fail.
#[test]
fn incident_file_stretch() {
    box_trial(
        &module(),
        "12-incident-file",
        6,
        &[
            "NDB",
            "the NDB scheme",
            "Notifiable Data Breaches scheme",
            "the notifiable data breaches scheme",
            "notifiable data breach",
            "OAIC",
            "the OAIC",
            "Office of the Australian Information Commissioner",
            "the Australian Information Commissioner",
            "It's the NDB scheme, because serious harm is likely",
            "the NDB scheme and the OAIC",
            "the OAIC, under the NDB scheme",
            "the Notifiable Data Breaches scheme under the Privacy Act",
            "the NDB scheme, not GDPR",
        ],
        &[
            "GDPR",
            "ASD",
            "the Australian Signals Directorate",
            "the Privacy Act",
            "Privacy Act 1988",
            "the police",
            "under the Privacy Act",
            "the OAIC under GDPR",
            "the ASD and the OAIC",
            "the NDB scheme, not the NDB",
            "GDPR, not the NDB",
        ],
    );
}

/// The adventure plays to every ending, one good (reached by three routes)
/// and four fatal (AUTHORING section 15; plan section 31, item 6): the
/// computed best path is the plan's, each ending's path replays, and each
/// fatal ending's "Go back" step is on that path and is the scene whose
/// choice sealed it.
#[test]
fn the_quiet_weekend_plays_to_every_ending() {
    use trainer::story::engine::{best_path, replay};
    use trainer::story::{load_story, Ending};

    let m = module();
    let l = sp_choice::lesson(&m, "11-the-quiet-weekend");
    let s = load_story(&l.dir).unwrap_or_else(|e| panic!("{e:?}"));
    let p = |ids: &[&str]| ids.iter().map(|i| i.to_string()).collect::<Vec<_>>();

    let best = p(&[
        "start", "isolate", "memory", "backups", "vpn", "legal", "restore", "notify",
    ]);
    assert_eq!(best_path(&s).unwrap(), best);

    let endings = [
        (best.clone(), Ending::Good, None),
        // Powered off: memory lost, so the way in comes from Tom's advisory.
        (
            p(&[
                "start",
                "powered-off",
                "imaging",
                "tom",
                "vpn",
                "legal",
                "talks",
                "restore",
                "notify",
            ]),
            Ending::Good,
            None,
        ),
        (
            p(&[
                "start", "isolate", "backups", "tom", "vpn", "legal", "restore", "notify",
            ]),
            Ending::Good,
            None,
        ),
        (p(&["start", "wipe-now"]), Ending::Fatal, Some("start")),
        (
            p(&["start", "isolate", "memory", "backups", "pay-quick"]),
            Ending::Fatal,
            Some("backups"),
        ),
        (
            p(&["start", "powered-off", "backups", "pay-quick"]),
            Ending::Fatal,
            Some("backups"),
        ),
        (
            p(&[
                "start",
                "isolate",
                "memory",
                "backups",
                "vpn",
                "restore-blind",
            ]),
            Ending::Fatal,
            Some("vpn"),
        ),
        (
            p(&[
                "start",
                "isolate",
                "memory",
                "backups",
                "vpn",
                "legal",
                "restore",
                "say-nothing",
            ]),
            Ending::Fatal,
            Some("restore"),
        ),
    ];
    let mut reached = std::collections::BTreeSet::new();
    for (path, ending, decisive) in endings {
        let st = replay(&s, &path).unwrap_or_else(|(e, _)| panic!("{path:?}: {e:?}"));
        assert_eq!(st.ending, Some(ending), "{path:?}");
        let last = path.last().unwrap();
        assert_eq!(s.scenes[last].decisive.as_deref(), decisive, "{last}");
        if let Some(d) = decisive {
            assert!(path.contains(&d.to_string()), "{last}: go back to {d}");
        }
        reached.insert(last.clone());
    }
    // Every ending in the story is one of those.
    let all: std::collections::BTreeSet<String> = s
        .scenes
        .values()
        .filter(|sc| sc.ending.is_some())
        .map(|sc| sc.id.clone())
        .collect();
    assert_eq!(reached, all);
    // Powered off, the memory dump's pointer is gone: from the backups, the
    // way to vpn-bne's logs is hidden, so it comes only through Tom.
    assert!(
        replay(&s, &p(&["start", "powered-off", "backups", "vpn"])).is_err(),
        "the vpn choice needs memory-first"
    );
    // The good ending rests on the facts the final question asks about.
    let st = replay(&s, &best).unwrap();
    for fact in ["memory-first", "unpatched", "legal-insurer", "ndb"] {
        assert!(st.facts.contains(&fact.to_string()), "{fact}");
    }
}

/// sle-aro-ale: N(12000), dollars as a whole number. 15 thefts over 3 years
/// is an ARO of 5, and 2,400 × 5 = 12,000. The SLE given as the ALE, the
/// three years' total, multiplying by the years instead of the ARO,
/// dividing instead of multiplying and one theft's cost shared over the
/// count fail.
#[test]
fn sle_aro_ale_answer() {
    trial(
        &module(),
        "05-sle-aro-ale",
        &[
            "12000",
            "12,000",
            "$12,000",
            "$12000",
            "12000 dollars",
            "$12,000 a year",
            "12000.00",
            "about 12000",
        ],
        &[
            "2400", "2,400", "36000", "$36,000", "7200", "800", "480", "160", "12", "1200",
            "120000", "-12000", "",
        ],
    );
}

/// exposure-factor: N(30000). 500,000 × 30% = 150,000 a flood; once in 5
/// years is 0.2; 150,000 × 0.2 = 30,000. The SLE given as the ALE, × 5 for
/// "once in 5 years", the exposure factor left out (with and without the
/// × 5), the 30% used again for the ARO and the EF itself fail.
#[test]
fn exposure_factor_answer() {
    trial(
        &module(),
        "06-exposure-factor",
        &[
            "30000",
            "30,000",
            "$30,000",
            "$30,000 a year",
            "30000 dollars",
        ],
        &[
            "150000", "$150,000", "750000", "100000", "2500000", "45000", "30", "30%", "0.3",
            "6000", "300000", "",
        ],
    );
}

/// control-value: N(10000). The yearly cost is 15,000 ÷ 5 + 5,000 = 8,000,
/// so 30,000 - 12,000 - 8,000 = 10,000. The saving alone, either part of
/// the yearly cost left out, the whole installation in one year (with and
/// without the upkeep), before and after swapped (-26,000), the whole sum
/// the wrong way round (-10,000) and the cost added fail.
#[test]
fn control_value_answer() {
    trial(
        &module(),
        "08-control-value",
        &[
            "10000",
            "10,000",
            "$10,000",
            "$10,000 a year",
            "10000 dollars per year",
        ],
        &[
            "18000", "13000", "15000", "-2000", "3000", "-10000", "26000", "8000", "-26000", "",
        ],
    );
}

/// business-case, boxes 1 to 4: the plan's numbers. SLE 200,000 × 40% =
/// 80,000; ALE 80,000 × 0.25 = 20,000; with the racks 200,000 × 10% × 0.25
/// = 5,000; the racks' value 20,000 - 5,000 - 6,000 = 9,000. Each box
/// rejects the asset value or the SLE given for the ALE, × 4 for "once in 4
/// years", and the control-value mistakes (cost left out, ALE after left
/// out, cost added, wrong sign, SLEs used instead of ALEs).
#[test]
fn business_case_sums() {
    let m = module();
    let dir = "09-business-case";
    box_trial(
        &m,
        dir,
        0,
        &["80000", "80,000", "$80,000", "$80,000 a flood"],
        &["200000", "40", "8000", "20000", "120000", ""],
    );
    box_trial(
        &m,
        dir,
        1,
        &["20000", "$20,000", "$20,000 a year"],
        &["80000", "320000", "50000", "200000", "5000"],
    );
    box_trial(
        &m,
        dir,
        2,
        &["5000", "$5,000", "5,000 dollars a year"],
        &["20000", "80000", "2000", "15000", "50000"],
    );
    box_trial(
        &m,
        dir,
        3,
        &["9000", "$9,000", "$9,000 a year"],
        &[
            "15000", "14000", "21000", "-9000", "54000", "6000", "3000", "-21000",
        ],
    );
}

/// Box 5: insurance transfers the loss above the excess. V8 says "transferring"; Security
/// basics' Four ways to treat a risk taught "transfer (or share)", so share
/// and sharing pass too. The other three treatments, and "insurance" (the
/// means, not the treatment), fail.
#[test]
fn business_case_treatment() {
    box_trial(
        &module(),
        "09-business-case",
        4,
        &[
            "transfer",
            "Transfer.",
            "transferring",
            "risk transfer",
            "transfer the risk",
            "transfer the risk to the insurer",
            "transferring it to an insurer",
            "risk transference",
            "share",
            "sharing",
            "risk sharing",
            "share it with the insurer",
            "It's transfer, because the insurer pays",
            "transfer (insurance)",
            "transfer - insurance",
            "transfer, via the insurer",
            "transfer the risk to an insurance company",
            "transfer it to the insurance company",
            "transfer via insurance",
            "risk transfer via insurance",
            "transferring the risk to insurance",
            "transfer: the insurer pays",
            "transfer to a third party",
            "transfer the risk to a third-party insurer",
            "transfer, not acceptance",
        ],
        &[
            "avoid",
            "avoiding",
            "accept",
            "accepting the risk",
            "mitigate",
            "mitigating",
            "reduce",
            "insurance",
            "flood insurance",
            "transfer or accept",
            "residual",
            "deflect",
            "accept the excess",
            "insurance company",
            "a third party",
            "transfer, accept",
            "transfer, not sharing",
            "accept, not transfer",
        ],
    );
}

/// Box 6, the judgement the lessons didn't ask: with insurance Larkspur
/// still pays the $60,000 excess per flood (ALE 15,000), so the insurance's
/// value is 20,000 - 15,000 - 5,500 = -500 a year against the racks' 9,000.
/// The insurance is the cheaper buy ($5,500 against $6,000), and leaving
/// the excess out gives it 14,500, so both shortcuts point the wrong way.
/// The racks pass, alone or with one of a closed list of reasons that are
/// true of these figures (not the insurance, over or rather than it,
/// $9,000 against -$500, the insurance loses money, is negative, is worth
/// less or -500, gives -500, or costs more; the racks save or are worth
/// $9,000, optionally "a year", or are better value); there's no free
/// tail after the separator, so "racks, insurance is cheaper", "...costs
/// less", "...isn't worse", "...is worth 14,500" and "...is better" fail.
/// Insurance (for either shortcut's reason), both, neither and either-or
/// fail.
#[test]
fn business_case_better_value() {
    box_trial(
        &module(),
        "09-business-case",
        5,
        &[
            "the racks",
            "racks",
            "Racks.",
            "raised racks",
            "the raised racks",
            "buy the racks",
            "go with the racks",
            "the racks are better value",
            "the racks, not the insurance",
            "racks over insurance",
            "the racks rather than insurance",
            "racks: $9,000 against -$500",
            "the racks (9000 vs -500)",
            "It's the racks, because the insurance costs more than it saves",
            "racks; the insurance is worth -500",
            "racks, the insurance is worse",
            "racks, because the insurance is worse",
            "the racks, the insurance loses $500",
            "racks, insurance loses money",
            "racks - insurance is negative",
            "the racks, insurance is worth less",
            "the racks win",
            "definitely the racks",
            "racks, insurance would lose money",
            "racks, insurance is worth -$500",
            "racks, insurance gives -500",
            "the racks, because they save $9,000 a year",
            "racks, they save 9000",
            "racks ($9,000 a year)",
            "the racks, worth $9,000 a year",
            "racks, 9000",
            "racks, since they're worth 9000",
            "racks, insurance is worth -500 a year",
            "the racks, insurance loses $500 a year",
            "the racks, insurance costs more",
            "racks, they're better value",
        ],
        &[
            "insurance",
            "the insurance",
            "flood insurance",
            "both",
            "neither",
            "racks and insurance",
            "racks or insurance",
            "insurance, it covers more",
            "not the racks",
            "the insurance, not the racks",
            "9000",
            "insurance, it's cheaper",
            "the insurance, because it's cheaper",
            "insurance - it costs less",
            "the insurance, worth 14,500 a year",
            "racks, insurance",
            "racks, the insurance",
            "the insurance wins",
            "racks, insurance is better",
            "racks; insurance is the better value",
            "racks, the insurance is better",
            "racks, the insurance is better value",
            "racks, insurance is worth more",
            "racks, insurance would be better",
            "racks, insurance has more value",
            "definitely the insurance",
            "racks, insurance is worth 14,500",
            "racks, insurance is 14,500",
            "racks, insurance gives 14500",
            "racks, insurance only saves 14,500",
            "racks, insurance saves only 14,500",
            "racks, insurance is cheaper",
            "racks, insurance costs less",
            "racks, insurance isn't worse",
            "racks, insurance is cheaper, so racks",
            "the racks, because they're cheaper than insurance is",
            "racks, it's cheaper",
            "racks, 14500",
            "racks, they save 14,500",
            "racks, insurance is worth 14,500 a year",
            "racks (14,500)",
            "racks, they cost 9000",
        ],
    );
}

/// Box 7: Lena's numbered steps for a flood are a procedure: a runbook or
/// an SOP. A playbook fails (it's for a kind of security incident, and a
/// flood is an operations event), and so do a policy, a guideline, a
/// standard and the plans the steps carry out.
#[test]
fn business_case_document() {
    box_trial(
        &module(),
        "09-business-case",
        6,
        &[
            "runbook",
            "a runbook",
            "the flood runbook",
            "run book",
            "SOP",
            "an SOP",
            "standard operating procedure",
            "a standard operating procedure (SOP)",
            "procedure",
            "a procedure",
            "the cold-room procedure",
            "Ben's flood procedure",
            "It's a runbook, because it's numbered steps",
            "an emergency procedure",
            "flood response procedure",
            "emergency response procedure",
            "step-by-step procedure",
            "standard procedure",
            "the flood response runbook",
            "a runbook for the cold room",
            "SOP for floods",
            "a runbook for floods in the cold room",
            "runbook, not a playbook",
        ],
        &[
            "playbook",
            "a playbook",
            "the flood playbook",
            "policy",
            "a policy",
            "guideline",
            "a guideline",
            "plan",
            "a plan",
            "business continuity plan",
            "the BCP",
            "disaster recovery plan",
            "a standard",
            "checklist",
            "incident response plan",
            "standard",
            "a response plan",
            "standard policy",
            "a playbook for floods in the cold room",
            "a plan for floods in the cold room",
            "runbook, not an SOP",
            "a playbook, not a runbook",
        ],
    );
}

/// Stretch: the risk left after the racks is residual risk. Inherent,
/// accepted and "remaining" risk, and the amount, fail.
#[test]
fn business_case_stretch() {
    box_trial(
        &module(),
        "09-business-case",
        7,
        &[
            "residual",
            "residual risk",
            "the residual risk",
            "Residual risk.",
            "It's residual risk, because the racks don't stop floods",
            "residual risk (about $5,000 a year)",
            "residual risk, $5,000 a year",
            "residual risk, about 5000 a year",
            "residual risk of $5,000",
            "residual risk $5,000 a year",
            "residual risk about $5,000",
            "residual risk is $5,000",
            "residual risk around $5,000 a year",
            "residual risk, not inherent",
        ],
        &[
            "inherent",
            "inherent risk",
            "accepted",
            "accepted risk",
            "remaining",
            "remaining risk",
            "the risk appetite",
            "tolerance",
            "inherent risk $5,000",
            "residual risk is inherent",
            "accepted risk about $5,000",
            "5000",
            "$5,000",
            "residual, not residual risk",
            "inherent, not residual",
        ],
    );
}

/// sla-maths, box 1: 30 × 24 × 60 = 43,200 minutes × 0.001 = 43.2. A
/// 31-day month (44.64), a 365-day year (525.6), the time up (43156.8),
/// 0.01 for 99.9% (432), hours (0.72), hours rounded early then turned
/// into minutes (42), a whole number (43), 99.5%'s figure (216) and a
/// decimal slip (4.32) fail.
#[test]
fn sla_maths_allowed_downtime() {
    box_trial(
        &module(),
        "03-sla-maths",
        0,
        &["43.2", "43.20", "43.2 minutes", "about 43.2", "43.2 mins"],
        &[
            "44.64", "525.6", "43156.8", "43,156.8", "432", "0.72", "42", "43", "216", "4.32",
            "0.1", "",
        ],
    );
}

/// Box 2: the maintenance announced nine days ahead is left out, so 40
/// minutes count: (43,200 - 40) ÷ 43,200 = 99.907%. Counting the
/// maintenance (99.838), rounding too far (99.9, 99.91, which a 31-day
/// month also gives), not rounding (99.907407), the fraction and the time
/// down fail.
#[test]
fn sla_maths_availability() {
    box_trial(
        &module(),
        "03-sla-maths",
        1,
        &["99.907", "99.907%", "99.907 %", "about 99.907"],
        &[
            "99.838",
            "99.9",
            "99.91",
            "99.907407",
            "0.999",
            "0.99907",
            "0.093",
            "99.84",
            "100",
        ],
    );
}

/// Box 3: 99.907% meets 99.9%, so no credit, in the label's form ("0% of
/// the fee"), after "the credit is", or in words ("nothing owed", "not
/// owed"). A bare "no" passes: read against the label ("Service credit
/// owed"), it says none is owed, which is the right judgement. Kenji's 10%
/// (the announced maintenance counted), the 25% tier, any other amount and
/// an either-or fail.
#[test]
fn sla_maths_credit() {
    box_trial(
        &module(),
        "03-sla-maths",
        2,
        &[
            "0",
            "0%",
            "zero",
            "none",
            "nil",
            "no credit",
            "no credit owed",
            "nothing",
            "0, because the maintenance doesn't count",
            "none: the target was met",
            "0 percent",
            "It's 0",
            "0 (the target was met)",
            "No.",
            "0% of the fee",
            "0% of September's fee",
            "nothing is owed",
            "nothing owed",
            "none owed",
            "not owed",
            "none at all",
            "no credit at all",
            "the credit is 0%",
            "credit is 0",
            "the credit is nothing",
            "credit: 0%",
            "the service credit is 0",
            "credit owed is none",
            "the credit is 0% of the fee",
            "0%, not 10%",
            "none, not a 10% credit",
        ],
        &[
            "10",
            "10%",
            "25",
            "25%",
            "5",
            "100",
            "0.5",
            "1",
            "10, as it was below",
            "not sure",
            "0 or 10",
            "credit owed: none, actually 10%",
            "nothing, 10%",
            "not",
            "the credit is 10%",
            "credit: 25%",
            "the credit is",
            "0%, not zero",
            "10%, not 0",
        ],
    );
}

/// onboard-the-vendor, box 1: a finished specification sent out for
/// prices only is an RFQ. RFP (no approach was asked for), RFI, EOI,
/// tender and a quote fail, and so does naming two.
#[test]
fn onboard_the_vendor_document() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        0,
        &[
            "RFQ",
            "an RFQ",
            "rfq",
            "request for quote",
            "request for quotation",
            "a request for quotes",
            "Request for quotation (RFQ)",
            "It's an RFQ, because only prices were asked",
            "RFQ - only prices were asked",
            "an RFQ, not an RFP",
            "I'd say RFQ.",
            "a quote request",
        ],
        &[
            "RFP",
            "an RFP",
            "RFI",
            "EOI",
            "tender",
            "request for proposal",
            "request for information",
            "quote",
            "a quote",
            "RFQ or RFP",
            "RFP, RFQ",
            "RFQ and RFP",
            "",
        ],
    );
}

/// Box 2: one depot's work under the master terms is a SOW (a work order
/// is the same thing). The MSA itself, an SLA and "contract" fail.
#[test]
fn onboard_the_vendor_clause_4() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        1,
        &[
            "SOW",
            "a SOW",
            "an SOW",
            "statement of work",
            "a statement of work",
            "a separate SOW for each depot",
            "SOW per depot",
            "work order",
            "statement of work (SOW)",
            "It's a SOW, because it's one piece of work",
            "a SOW, not an MSA",
            "SOW under the MSA",
            "a SOW under the master terms",
            "statement of work under these terms",
        ],
        &[
            "MSA",
            "the MSA",
            "SLA",
            "contract",
            "a contract",
            "master services agreement",
            "NDA",
            "SOW and MSA",
            "MOU",
            "MSA under the SOW",
            "under the MSA",
        ],
    );
}

/// Box 3: 43,200 × 0.005 = 216 minutes. 99.9%'s 43.2, a 31-day month
/// (223.2), a 365-day year (2628), the time up (42984), 0.01 (432) and
/// hours (3.6) fail.
#[test]
fn onboard_the_vendor_allowed_downtime() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        2,
        &["216", "216 minutes", "216.0", "about 216"],
        &[
            "43.2", "223.2", "2628", "42984", "42,984", "432", "3.6", "21.6", "225", "",
        ],
    );
}

/// Box 4, the judgement no lesson asked: the vendor's own report says
/// "SLA met". The planned work announced a week ahead is left out, but the
/// urgent patch announced 2 hours ahead counts, so 225 minutes against
/// 216 allowed (99.479%): a 10% credit. Kelvin Bay's figure (0, the patch
/// left out) and counting the announced work too (25%, 99.271%) fail.
#[test]
fn onboard_the_vendor_credit() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        3,
        &["10", "10%", "10 %", "ten", "10 percent"],
        &["0", "25", "25%", "5", "100", "99.479", "9", ""],
    );
}

/// Box 5: clause 9 is a right to audit; "audit rights" and "right to
/// inspect" name the same clause and pass. What Kelvin Bay offers instead
/// (an attestation), the clause number alone and other agreements fail.
#[test]
fn onboard_the_vendor_struck_clause() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        4,
        &[
            "right to audit",
            "the right to audit",
            "right-to-audit",
            "right-to-audit clause",
            "a right to audit clause",
            "audit clause",
            "the audit clause",
            "audit rights",
            "right to inspect",
            "Clause 9, the right to audit",
            "right to audit (clause 9)",
            "It's the right to audit, because Larkspur inspects them",
            "inspection clause",
            "the audit rights clause",
            "an audit rights clause",
        ],
        &[
            "attestation",
            "compliance attestation",
            "NDA",
            "SLA",
            "questionnaire",
            "clause 9",
            "audit",
            "audit report",
            "the right to be forgotten",
            "right to audit or attestation",
            "inspection",
        ],
    );
}

/// Box 6: under clause 11 as drafted, Kelvin Bay uses the list and the
/// recordings only as Larkspur instructs: a processor. Controller,
/// subprocessor, owner, custodian and either-or fail.
#[test]
fn onboard_the_vendor_processor() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        5,
        &[
            "processor",
            "data processor",
            "the processor",
            "a processor",
            "Larkspur's processor",
            "processor for clause 11",
            "processor, as Larkspur instructs it",
            "It's the processor, because it only follows Larkspur's instructions",
            "processor, not a controller",
            "the processor (clause 11)",
            "processor only",
            "processor acting on instructions",
        ],
        &[
            "controller",
            "data controller",
            "subprocessor",
            "sub-processor",
            "owner",
            "data owner",
            "custodian",
            "processor and controller",
            "processor or controller",
            "controller, processor",
            "joint controller",
        ],
    );
}

/// Box 7: Kelvin Bay chose the training use itself, so for that use it is a
/// controller. Processor, joint controller (Larkspur takes no part in the
/// decision), subprocessor and owner fail.
#[test]
fn onboard_the_vendor_controller() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        6,
        &[
            "controller",
            "a controller",
            "data controller",
            "the controller",
            "a controller for that use",
            "controller for the training",
            "controller of the recordings",
            "a controller in its own right",
            "controller, it chose that use",
            "It's a controller, because it decides the purpose",
            "controller (for training)",
            "controller, not a processor",
            "controller for training",
            "a controller for training",
            "controller for its own purpose",
            "an independent controller",
        ],
        &[
            "processor",
            "data processor",
            "subprocessor",
            "joint controller",
            "a joint controller",
            "owner",
            "controller and processor",
            "controller or processor",
            "still a processor",
            "co-controller",
            "processor, controller",
            "independent processor",
            "controller for Larkspur",
        ],
    );
}

/// Box 8: a likely lawsuit calls for a legal hold, which beats Kelvin
/// Bay's 90-day deletion. "On them", "on the readings and calls" and the
/// like come from a closed list, with no free tail, so "put a legal hold
/// on them or retention" fails, and a bracket after it must be one of a few
/// reasons, so "(or retention)" fails too. Retention, restriction, backups,
/// e-discovery and "hold" alone fail.
#[test]
fn onboard_the_vendor_legal_hold() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        7,
        &[
            "legal hold",
            "a legal hold",
            "litigation hold",
            "a litigation hold",
            "Legal hold.",
            "a legal hold on them",
            "a legal hold on the readings and calls",
            "legal hold, including Kelvin Bay's copies",
            "It's a legal hold, because Hollin may sue",
            "legal hold - tell Kelvin Bay",
            "legal hold (stop the 90-day deletion)",
            "legal hold, to stop the deletion",
            "a legal hold, to stop the 90-day deletion",
            "put a legal hold on them",
            "place a legal hold on the records",
            "apply a litigation hold",
            "a legal hold notice",
            "a legal hold on 21 October's readings",
            "a legal hold on the 21 October records",
            "a legal hold over all the data",
            "a legal hold on Kelvin Bay's copies",
            "a legal hold on everything",
            "legal hold on all of them",
            "a legal hold on all records from 21 October",
            "legal hold, Hollin may sue",
        ],
        &[
            "retention",
            "retention policy",
            "a retention policy",
            "hold",
            "a hold",
            "processing restriction",
            "restriction",
            "backup",
            "archive",
            "e-discovery",
            "retention, legal hold",
            "legal hold or retention",
            "deletion",
            "preservation hold",
            "put them on hold",
            "a hold notice",
            "put a retention policy on them",
            "put a legal hold on them or retention",
            "a legal hold on them or retention",
            "a legal hold on the records or delete them",
            "legal hold on them and retention",
            "a legal hold on them (or retention)",
            "legal hold (or retention)",
            "a legal hold (retention)",
        ],
    );
}

/// Stretch: an independent auditor's report or a certificate is a
/// compliance attestation; both forms pass, as Kelvin Bay offers one of
/// each. The right to audit, a questionnaire, an acknowledgement and
/// "report" alone fail.
#[test]
fn onboard_the_vendor_stretch() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        8,
        &[
            "attestation",
            "an attestation",
            "compliance attestation",
            "a compliance attestation",
            "audit report",
            "an audit report",
            "independent audit report",
            "the independent auditor's report",
            "auditor's report and certificate",
            "certification",
            "certificate",
            "independent report",
            "third-party attestation",
            "It's an attestation, because an outside auditor vouches",
        ],
        &[
            "right to audit",
            "questionnaire",
            "acknowledgement",
            "NDA",
            "report",
            "a report",
            "SLA",
            "self-assessment",
            "audit",
            "attestation or audit",
            "vendor assessment",
        ],
    );
}

/// measure-awareness, box 1: 39 of the 260 staff clicked in August, 15%. The
/// fraction, the opened base (39 of 208), clickers over reporters (39 of
/// 52), the share who didn't click and May's rate fail.
#[test]
fn measure_awareness_click_rate() {
    box_trial(
        &module(),
        "08-measure-awareness",
        0,
        &[
            "15",
            "15%",
            "15.0",
            "15 percent",
            "about 15",
            "fifteen",
            "15 %",
        ],
        &["0.15", "18.75", "18.8", "19", "75", "85", "25", "20", "39"],
    );
}

/// Box 2: 52 of 260 reported, 20%. The fraction, the opened base (52 of
/// 208), the share who didn't report, May's 40% and reporters over
/// clickers fail.
#[test]
fn measure_awareness_report_rate() {
    box_trial(
        &module(),
        "08-measure-awareness",
        1,
        &["20", "20%", "20 percent", "twenty", "20.0"],
        &["0.2", "25", "80", "40", "133.3", "52", "15"],
    );
}

/// Box 3: Kenji isn't right. Clicks fell, but reports halved and the first
/// report took nearly seven times as long. A closed list of natural noes, with a
/// reason only after because, since or as, or a closed tail after the fact
/// verb (a figure such as "from 40% to 20%", or "and were slower"); so "no,
/// reports fell, so it works" fails, as do yes, not sure, partly and "no
/// idea".
#[test]
fn measure_awareness_kenji() {
    box_trial(
        &module(),
        "08-measure-awareness",
        2,
        &[
            "no",
            "No.",
            "nope",
            "not really",
            "not at all",
            "he's not",
            "he is not",
            "he isn't",
            "wrong",
            "he's wrong",
            "it got worse",
            "worse",
            "no, it got worse",
            "no, he's wrong",
            "no, reporting halved",
            "no, the report rate fell",
            "no - reports fell",
            "no, fewer people reported",
            "no, staff reported less",
            "no, because reports halved",
            "no, since reporting fell from 40% to 20%",
            "It's no",
            "no reports fell",
            "No, he isn't",
            "No, he is wrong",
            "no, the training isn't working",
            "No. Reports halved.",
            "no, clicks fell but reports halved",
            "no, it didn't",
            "not quite",
            "it didn't",
            "the training isn't working",
            "no, it doesn't work",
            "no, clicks fell, but reporting halved",
            "no, not really",
            "no, he's not right",
            "he is not right",
            "he isn't right",
            "no, the reports halved",
            "no, the reports fell",
            "no, reports dropped",
            "no, it hasn't",
            "the training hasn't worked",
            "no, the training has not worked",
            "no, it's not working",
            "No, the report rate fell from 40% to 20%",
            "no, the report rate fell from 40 to 20 per cent",
            "no, reporting got worse",
            "no, reports got worse",
            "no, reports dropped and were slower",
        ],
        &[
            "yes",
            "Yes.",
            "yes, clicks fell",
            "yes it works",
            "not sure",
            "maybe",
            "partly",
            "no idea",
            "kind of",
            "yes and no",
            "no, yes",
            "not",
            "it got better",
            "no, it improved",
            "nothing",
            "no, the training works",
            "the training works",
            "no, clicks fell",
            "no, it is working",
            "not quite yes",
            "no, reports fell, so it works",
            "no, reports fell from 40% to 20% so it works",
            "no, reports got better",
        ],
    );
}

/// Box 4: a managerial report leads with reporting: the report rate or the
/// time to report. The click rate, the open rate, completion and a risk
/// score fail, and so does pairing the click rate first.
#[test]
fn measure_awareness_lead_metric() {
    box_trial(
        &module(),
        "08-measure-awareness",
        3,
        &[
            "report rate",
            "the report rate",
            "reporting rate",
            "Report rate.",
            "reporting",
            "reports",
            "time to report",
            "time to first report",
            "the time to first report",
            "median time to report",
            "report rate and time to report",
            "time to report and report rate",
            "rate of reporting",
            "how many people reported",
            "how quickly people report",
            "the report rate, because reports are what defend",
            "It's the report rate",
            "report rate, not click rate",
            "the report rate, not the click rate",
            "report rate rather than click rate",
            "report rate over clicks",
            "report rate (20%)",
            "time to report (41 minutes)",
            "time to report (41 mins)",
            "report rate (20)",
            "percentage reported",
            "the share who reported",
            "time to report, not the click rate",
        ],
        &[
            "click rate",
            "the click rate",
            "clicks",
            "open rate",
            "click rate and report rate",
            "completion rate",
            "risk score",
            "opened",
            "report rate or click rate",
            "clicked",
            "training completion",
            "click rate, not report rate",
            "click rate (15%)",
            "report rate, not reporting",
            "report rate, and click rate",
            "percentage clicked",
            "report rate or click rate",
            "click rate and report rate",
        ],
    );
}

/// assurance-plan, box 1: a name and an address printed on every invoice
/// tell the testers nothing an outsider couldn't find, so it's an unknown
/// environment. Black box and zero knowledge (older names for it) pass;
/// known, partially known, grey box and white box fail.
#[test]
fn assurance_plan_environment() {
    box_trial(
        &module(),
        "09-assurance-plan",
        0,
        &[
            "unknown environment",
            "unknown",
            "Unknown.",
            "an unknown environment",
            "an unknown environment test",
            "unknown-environment test",
            "black box",
            "black-box",
            "a black box test",
            "blackbox testing",
            "zero knowledge",
            "a zero-knowledge test",
            "unknown environment (black box)",
            "It's an unknown environment",
            "unknown environment testing",
            "unknown, because they only get the name",
            "unknown environment, as the invoice address is public",
            "the unknown environment",
            "unknown pen test",
            "I think unknown",
            "an unknown environment penetration test",
            "unknown, black box",
            "unknown environment / black box",
            "unknown, they only get the name",
        ],
        &[
            "known",
            "known environment",
            "partially known",
            "partially known environment",
            "grey box",
            "gray box",
            "white box",
            "partially unknown",
            "unknown or partially known",
            "partially known, because they get the address",
            "a known environment test",
            "unknown and known",
            "black box or grey box",
            "not sure",
            "physical",
            "offensive",
            "unknown, grey box",
            "known, black box",
            "known, they only get the name",
        ],
    );
}

/// Box 2: job ads, certificate logs, the registry and a web archive are
/// other parties' records: passive (OSINT). Active, scanning and either-or
/// fail.
#[test]
fn assurance_plan_passive() {
    box_trial(
        &module(),
        "09-assurance-plan",
        1,
        &[
            "passive",
            "Passive.",
            "passive reconnaissance",
            "passive recon",
            "OSINT",
            "osint",
            "passive OSINT",
            "passive (OSINT)",
            "passive - OSINT",
            "all passive",
            "It's passive",
            "open-source intelligence",
            "open source intelligence (OSINT)",
            "passive, because nothing reaches Larkspur",
            "passive recon, as they're other parties' records",
            "they're passive",
            "they are all passive",
            "it's all passive",
            "passive, nothing reaches Larkspur",
        ],
        &[
            "active",
            "active reconnaissance",
            "scanning",
            "passive and active",
            "active recon",
            "passive or active",
            "mostly passive",
            "active, passive",
            "exploitation",
            "footprinting",
            "not passive",
            "they're active",
            "they're passive and active",
            "active, nothing reaches Larkspur",
        ],
    );
}

/// Box 3: step 4 connects to booking's server to read its banner, which is
/// active, so it breaks week one's passive-only rule. The other steps and
/// two steps together fail.
#[test]
fn assurance_plan_step() {
    box_trial(
        &module(),
        "09-assurance-plan",
        2,
        &[
            "4",
            "four",
            "Four.",
            "step 4",
            "step four",
            "Step 4.",
            "line 4",
            "#4",
            "number 4",
            "no. 4",
            "4, the banner",
            "step 4: connecting to the web server",
            "step 4 (the banner)",
            "It's step 4",
            "4, because it reaches booking's server",
            "step 4 - banner grabbing",
            "4 - reading the banner",
        ],
        &[
            "1",
            "2",
            "3",
            "5",
            "step 5",
            "4 and 5",
            "steps 4 and 5",
            "none",
            "step 2",
            "45",
            "14",
            "4 or 5",
            "the banner",
            "step 3",
        ],
    );
}

/// Box 4: Tom's note pivots from victims to capability to infrastructure:
/// the Diamond Model. The Kill Chain, ATT&CK and the life cycle fail.
#[test]
fn assurance_plan_model() {
    box_trial(
        &module(),
        "09-assurance-plan",
        3,
        &[
            "diamond",
            "Diamond Model",
            "the Diamond Model",
            "diamond model of intrusion analysis",
            "the Diamond Model of Intrusion Analysis",
            "It's the Diamond Model",
            "Diamond.",
            "the diamond model, because it pivots between corners",
            "Diamond Model (pivoting)",
            "the diamond model (pivoting between corners)",
        ],
        &[
            "kill chain",
            "the cyber kill chain",
            "ATT&CK",
            "MITRE ATT&CK",
            "mitre",
            "diamond or kill chain",
            "kill chain and diamond",
            "the intelligence life cycle",
            "diamond kill chain",
            "kill chain (pivoting)",
        ],
    );
}

/// Box 5: the note names the victims, the capability and the infrastructure;
/// the adversary is the corner left blank. "Attacker" and "who's behind
/// it" pass; the three named corners fail.
#[test]
fn assurance_plan_blank_corner() {
    box_trial(
        &module(),
        "09-assurance-plan",
        4,
        &[
            "adversary",
            "the adversary",
            "Adversary.",
            "the adversary corner",
            "attacker",
            "the attacker",
            "who's behind it",
            "who is behind it",
            "the adversary's corner",
            "It's the adversary",
            "the adversary, because they still don't know who",
            "adversary, they don't know who",
        ],
        &[
            "capability",
            "infrastructure",
            "victim",
            "the victim",
            "the victims",
            "infrastructure corner",
            "adversary and capability",
            "capability or adversary",
            "the server",
            "nothing",
            "victim, they don't know who",
        ],
    );
}

/// Box 6: the nine are chosen by what each did, so it's corrective;
/// remedial, its plain-English name, passes. Targeted (Kenji's team, by
/// role), initial, ongoing and the delivery alone fail.
#[test]
fn assurance_plan_training() {
    box_trial(
        &module(),
        "09-assurance-plan",
        5,
        &[
            "corrective",
            "corrective training",
            "Corrective.",
            "remedial",
            "remedial training",
            "corrective, one-to-one",
            "one-to-one corrective training",
            "corrective (one-to-one)",
            "corrective sessions",
            "It's corrective",
            "corrective, because each fell for it",
            "corrective coaching",
            "corrective, they each failed",
        ],
        &[
            "targeted",
            "targeted training",
            "ongoing",
            "initial",
            "onboarding",
            "one-to-one",
            "one-to-many",
            "corrective or targeted",
            "targeted corrective",
            "targeted and corrective",
            "ongoing training",
            "general, they each failed",
        ],
    );
}

/// Box 7: 91 of 260 reported in October, 35%. The fraction, the opened base
/// (91 of 214), the share who didn't report, the click rate (26 of 260)
/// and the password share fail.
#[test]
fn assurance_plan_report_rate() {
    box_trial(
        &module(),
        "09-assurance-plan",
        6,
        &["35", "35%", "35.0", "35 percent", "thirty-five", "about 35"],
        &["0.35", "42.5", "43", "65", "10", "3.5", "91", "20"],
    );
}

/// Box 8: Hollin's schedule against what Larkspur has, ending in a list of
/// what's missing: a gap analysis. Benchmarking (Hugo's February
/// comparison), self-assessment and either-or fail.
#[test]
fn assurance_plan_gap_analysis() {
    box_trial(
        &module(),
        "09-assurance-plan",
        7,
        &[
            "gap analysis",
            "a gap analysis",
            "Gap analysis.",
            "gap assessment",
            "a gap assessment",
            "the gap analysis",
            "gap analysis against Hollin's schedule",
            "a gap analysis against the 32 controls",
            "It's a gap analysis",
            "gap analysis, because she lists what's missing",
            "gap analysis (against the schedule)",
            "gap analysis of the schedule",
            "a gap analysis of Hollin's schedule",
            "gap analysis, against Hollin's schedule",
        ],
        &[
            "benchmarking",
            "self-assessment",
            "a self-assessment",
            "compliance audit",
            "assessment",
            "gap analysis or benchmarking",
            "benchmarking and gap analysis",
            "an internal audit",
            "examination",
            "gap",
            "benchmarking of the schedule",
            "gap analysis (or benchmarking)",
            "audit, against Hollin's schedule",
        ],
    );
}

/// Stretch: a firewall rule checked against what it's set to do is a
/// functional test. Behavioural and either-or fail.
#[test]
fn assurance_plan_stretch() {
    box_trial(
        &module(),
        "09-assurance-plan",
        8,
        &[
            "functional",
            "functional testing",
            "a functional test",
            "Functional.",
            "functional test",
            "a functional test of the firewall",
            "functional testing of the firewall rule",
            "It's functional",
            "functional, because it checks one rule",
        ],
        &[
            "behavioural",
            "behavioral",
            "behavioural testing",
            "functional or behavioural",
            "functional and behavioural",
            "a penetration test",
            "known environment",
            "a firewall test",
            "integrated",
        ],
    );
}

/// exam-format: (90 - 15) ÷ 87 = 0.862, so 0.9 minutes. The PBQs' time
/// never taken off (90 ÷ 87), the time left shared among all 90 (75 ÷ 90),
/// seconds (51.7), too many places, and rounding too early all fail.
#[test]
fn exam_format_answer() {
    trial(
        &module(),
        "01-exam-format",
        &[
            "0.9",
            "0.90",
            ".9",
            "0.9 minutes",
            "about 0.9",
            "0.9 minutes each",
            "0.9 per question",
        ],
        &[
            "1.0", "1", "1.03", "0.8", "0.83", "52", "51.7", "0.86", "0.862", "5", "75", "87",
            "54", "",
        ],
    );
}

/// domains-and-weights, box 1: 27% × 90 = 24.3, so about 24 questions.
/// The weight itself, the unrounded 24.3, rounding up, the second domain's
/// share and a slipped decimal point fail.
#[test]
fn domains_and_weights_heaviest() {
    box_trial(
        &module(),
        "02-domains-and-weights",
        0,
        &["24", "about 24", "24 questions", "twenty-four", "around 24"],
        &["27", "24.3", "25", "22", "21.6", "0.27", "243", "27%", ""],
    );
}

/// Box 2: 24% + 27% = 51%, so 2.0 and 4.0, by number or name, in either
/// order. Every other pair, "or", a single domain, three domains and 2.4
/// fail.
#[test]
fn domains_and_weights_pair() {
    box_trial(
        &module(),
        "02-domains-and-weights",
        1,
        &[
            "2 and 4",
            "2.0 and 4.0",
            "4 and 2",
            "2 & 4",
            "2+4",
            "2, 4",
            "domains 2 and 4",
            "domain 2 and domain 4",
            "threats and operations",
            "2.0 Threats, Vulnerabilities, and Attacks and 4.0 Security Operations",
            "Threats, Vulnerabilities, and Attacks and Security Operations",
            "security operations and threats",
            "2 and 4 (51%)",
            "2 and 4, 51%",
            "2.0 and 4.0 at 51%",
            "2 and 4 together",
            "two and four",
            "It's 2 and 4.",
            "2 and 4 because 24 + 27 = 51",
            "2.0 (24%) and 4.0 (27%)",
            "2 and 4 (24% + 27% = 51%)",
            "2 and 4, together 51%",
            "2.0 and 4.0, at 51%",
        ],
        &[
            "1 and 4",
            "3 and 4",
            "2 and 3",
            "2 or 4",
            "2.4",
            "4",
            "2",
            "2, 3 and 4",
            "2 and 4 and 5",
            "security and threats",
            "24",
            "2 and 4 (50%)",
            "2 and 4 (24% + 27% = 50%)",
            "2 (24%)",
            "",
        ],
    );
}

/// pbq-firewall, every box: an allow verb (allow, permit, accept, pass) or
/// a deny verb (deny, block, drop, reject) and the one port, either way
/// round, with tcp or udp, "port", a service name where it has one (also
/// "https on port 443", "dns over udp 53", "443/tcp (https)"), "only" and a
/// reason. The wrong port, the wrong action, "any", a bare port or
/// action, and two ports in one box fail.
fn firewall_box(i: usize, pass: &[&str], fail: &[&str]) {
    box_trial(&module(), "04-pbq-firewall", i, pass, fail);
}

/// Rules 1 and 3: pharmacies and office staff use the pages, allow 443.
#[test]
fn pbq_firewall_web_pages() {
    let pass = [
        "allow 443",
        "Allow 443.",
        "permit tcp/443",
        "443 allow",
        "allow https",
        "allow tcp 443",
        "allow port 443",
        "allow 443 only",
        "allow 443/tcp",
        "accept tcp port 443",
        "443, allow",
        "allow - 443",
        "allow on 443",
        "443 permitted",
        "pass 443",
        "It's allow 443",
        "allow 443 because the pages are HTTPS",
        "Allow HTTPS 443",
        "allow 443 (https)",
        "allow HTTPS (443)",
        "permit 443/https",
        "allow https/443",
        "allow https on port 443",
        "allow https on 443",
        "allow https, port 443",
        "allow https (port 443)",
        "allow 443/tcp (https)",
    ];
    let fail = [
        "deny 443",
        "allow 444",
        "allow any",
        "allow",
        "443",
        "allow 443 and 22",
        "allow 8443",
        "deny https",
        "allow 80",
        "allow 443, deny 22",
        "block 443",
        "any allow",
        "allow ssh 443",
        "allow https 8443",
        "allow dns 443",
        "allow https (22)",
        "allow any 443",
        "allow 4430",
        "allow 1443",
        "allow https on port 22",
        "allow ssh on port 443",
        "allow https (port 80)",
        "",
    ];
    firewall_box(0, &pass, &fail);
    firewall_box(2, &pass, &fail);
}

/// Rule 2: dispatch is inside office, so it must be denied 443 above
/// rule 3's allow.
#[test]
fn pbq_firewall_dispatch_pages() {
    firewall_box(
        1,
        &[
            "deny 443",
            "block 443",
            "drop tcp/443",
            "443 deny",
            "deny https",
            "reject port 443",
            "blocked 443",
            "deny 443 because dispatch is in office",
            "block https 443",
            "deny HTTPS (443)",
            "deny 443 from dispatch",
            "deny 443 from the dispatch PC",
            "deny https on port 443",
        ],
        &[
            "allow 443",
            "deny any",
            "deny 8443",
            "deny",
            "443",
            "deny 22",
            "deny all",
            "deny ssh 443",
            "deny 443 from office",
            "",
            "deny https on port 8443",
        ],
    );
}

/// Rule 4: dispatch's order feed, allow 8443; 443 fails, as rule 2 has
/// already denied it.
#[test]
fn pbq_firewall_dispatch_feed() {
    firewall_box(
        3,
        &[
            "allow 8443",
            "permit tcp/8443",
            "8443 allow",
            "allow port 8443",
            "allow 8443 only",
        ],
        &[
            "allow 443",
            "deny 8443",
            "allow https",
            "allow 8080",
            "allow any",
            "allow 443 and 8443",
            "allow https 8443",
            "allow 8443 (https)",
            "",
        ],
    );
}

/// Rule 5: the admins' SSH, allow 22; Telnet's 23 and remote desktop's
/// 3389 fail.
#[test]
fn pbq_firewall_admin_ssh() {
    firewall_box(
        4,
        &[
            "allow 22",
            "allow ssh",
            "permit tcp/22",
            "22 allow",
            "allow port 22",
            "allow SSH 22",
            "allow ssh (22)",
            "permit 22/ssh",
            "allow ssh on port 22",
            "allow ssh on 22",
            "allow 22/tcp (ssh)",
        ],
        &[
            "allow 23",
            "deny 22",
            "allow any",
            "allow 443",
            "allow 3389",
            "allow ssh 443",
            "allow ssh 23",
            "allow https 22",
            "",
            "allow ssh on port 443",
        ],
    );
}

/// Rule 6: the portal's look-ups, allow 53; 5353 and 853 fail.
#[test]
fn pbq_firewall_dns() {
    firewall_box(
        5,
        &[
            "allow 53",
            "allow dns",
            "permit udp/53",
            "allow udp 53",
            "53 allow",
            "allow tcp/udp 53",
            "allow 53/udp",
            "allow DNS (53)",
            "allow dns 53",
            "allow tcp and udp 53",
            "allow 53 tcp and udp",
            "allow dns on 53",
            "allow dns over udp 53",
            "allow 53/udp (dns)",
        ],
        &[
            "allow 5353",
            "deny 53",
            "allow any",
            "allow 443",
            "allow 853",
            "allow dns 853",
            "allow https 53",
            "",
            "allow dns on 443",
            "allow dns over udp 853",
        ],
    );
}

/// pbq-logs, box 1: kb-mreid added itself to it-admins, vertical privilege
/// escalation. Horizontal escalation, lateral movement, account takeover,
/// brute force and "escalation" alone fail.
#[test]
fn pbq_logs_attack() {
    box_trial(
        &module(),
        "05-pbq-logs",
        0,
        &[
            "privilege escalation",
            "Privilege escalation.",
            "vertical privilege escalation",
            "privilege escalation (vertical)",
            "escalation of privilege",
            "elevation of privilege",
            "privilege elevation",
            "privesc",
            "a privilege escalation",
            "it's privilege escalation",
            "admin privilege escalation",
            "privilege escalation, adding itself to it-admins",
            "privilege escalation by adding itself to it-admins",
            "privilege escalation because it added itself to it-admins",
            "privilege escalation, not lateral movement",
        ],
        &[
            "horizontal privilege escalation",
            "lateral movement",
            "account takeover",
            "brute force",
            "escalation",
            "privilege",
            "credential stuffing",
            "privilege escalation or lateral movement",
            "ransomware",
            "",
            "privilege escalation, not vertical escalation",
            "lateral movement, not privilege escalation",
        ],
    );
}

/// Box 2: Tuesday's 01:12 sign-in came from 203.0.113.91; Monday's
/// 198.51.100.17 is Kelvin Bay's usual address.
#[test]
fn pbq_logs_address() {
    box_trial(
        &module(),
        "05-pbq-logs",
        1,
        &[
            "203.0.113.91",
            "from 203.0.113.91",
            "the address 203.0.113.91",
            "IP 203.0.113.91",
            "203.0.113.91 because it's new",
            "203.0.113.91, the Tuesday login",
            "203.0.113.91, not 198.51.100.17",
        ],
        &[
            "198.51.100.17",
            "203.0.113.0/24",
            "203.0.113.9",
            "10.20.5.10",
            "203.0.113.91 and 198.51.100.17",
            "",
            "203.0.113.91, the Monday login",
            "203.0.113.91, not 203.0.113.91",
            "198.51.100.17, not 203.0.113.91",
        ],
    );
}

/// Box 3: kb-mreid; Monday's swhitlock and ltran, the group and a bare
/// "Kelvin Bay" fail.
#[test]
fn pbq_logs_account() {
    box_trial(
        &module(),
        "05-pbq-logs",
        2,
        &[
            "kb-mreid",
            "KB-MREID",
            "the kb-mreid account",
            "account kb-mreid",
            "kbmreid",
            "kb_mreid",
            "user kb-mreid",
            "kb-mreid (Kelvin Bay)",
            "the Kelvin Bay account kb-mreid",
            "kb-mreid because it added itself",
            "kb-mreid's account",
            "Kelvin Bay's account, kb-mreid",
            "kb-mreid, not swhitlock",
            "Kelvin Bay's kb-mreid account",
            "the vendor account kb-mreid",
        ],
        &[
            "swhitlock",
            "ltran",
            "it-admins",
            "mreid",
            "kb-mreid and swhitlock",
            "Kelvin Bay",
            "kb-mreid's",
            "",
            "kb-mreid, not Kelvin Bay's account",
            "the vendor account ltran",
            "Kelvin Bay's swhitlock account",
        ],
    );
}

/// Box 4: 01:16:45 on Tuesday 13 October (the drill), in dir.log, with or
/// without seconds, the date, am, the offset or "Larkspur time". The sign-in, the file server's lines, Monday's
/// decoys, pm and the wrong day fail.
#[test]
fn pbq_logs_time() {
    box_trial(
        &module(),
        "05-pbq-logs",
        3,
        &[
            "01:16:45",
            "1:16:45",
            "01:16",
            "1:16",
            "1:16 am",
            "1.16am",
            "at 01:16:45",
            "01:16:45 on 13 October",
            "2026-10-13T01:16:45",
            "2026-10-13 01:16:45",
            "01:16:45 +11:00",
            "01:16:45 (+11:00)",
            "Tuesday at 1:16 am",
            "13 October at 01:16",
            "01:16:45 AEDT",
            "01:16 because the dir log shows it",
            "01:16:45 Larkspur time",
            "Tuesday 13 October at 1:16 am",
            "01:16:45, not 01:12",
        ],
        &[
            "01:12",
            "01:12:09",
            "01:24:02",
            "01:25",
            "09:14",
            "13:05",
            "1:16 pm",
            "13:16",
            "01:16 on 12 October",
            "01:16:45 on 3 November",
            "2026-10-12 01:16:45",
            "01:17",
            "1:16:46",
            "",
            "01:16:45, not 01:16",
            "01:12, not 01:16:45",
        ],
    );
}

/// Box 5: the attacker is still connected, so disable the account or end
/// its VPN session, or both, alone or with a password reset or the group's
/// removal. Removing the group or resetting the password alone, blocking
/// the address and isolating the file server leave the attacker in; deleting sync7 is eradication, and restoring or rebuilding is
/// recovery.
#[test]
fn pbq_logs_containment() {
    box_trial(
        &module(),
        "05-pbq-logs",
        4,
        &[
            "disable the account",
            "disable kb-mreid",
            "Disable kb-mreid.",
            "disable the kb-mreid account",
            "lock kb-mreid out",
            "lock out the account",
            "suspend the account",
            "end the VPN session",
            "end its VPN session",
            "kill the session",
            "terminate kb-mreid's VPN session",
            "disconnect kb-mreid",
            "disable the account and end its session",
            "end the session, then disable the account",
            "revoke its access",
            "disable it",
            "cut off the VPN session",
            "disable the Kelvin Bay account",
            "disable kb-mreid because an attacker is using it",
            "reset the password and end the session",
            "disable the account and reset the password",
            "end the session and reset the password",
            "reset its password, then disable the account",
            "disable the account and remove it from it-admins",
            "disable kb-mreid's account",
            "disable the vendor account",
            "disable the user kb-mreid",
            "disconnect kb-mreid from the VPN",
            "kick them off the VPN",
        ],
        &[
            "remove kb-mreid from it-admins",
            "isolate fs-01",
            "block 203.0.113.91",
            "delete sync7",
            "delete the task",
            "restore fs-01",
            "rebuild fs-01",
            "reset the password",
            "disable the account and delete sync7",
            "block the address",
            "wipe fs-01",
            "disable",
            "end",
            "monitor the account",
            "disable sync7",
            "reset the password and remove it from it-admins",
            "change the password",
            "end the session and rebuild fs-01",
            "",
        ],
    );
}

/// Tidy: closed wrong-option contrasts, not a bare "not" reason (onboard), or the
/// residual noted in the whole-module re-review. Listed per box.
#[test]
fn onboard_the_vendor_contrast_trials() {
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        0,
        &[
            "RFQ, not RFP",
            "an RFQ, not an RFI",
            "RFQ, not a tender",
            "RFQ, not a request for proposal",
            "RFQ, not RFPs",
            "RFQ, because only prices",
        ],
        &[
            "RFQ, not RFQ",
            "RFQ, not an RFQ",
            "RFQ, not a quote request",
            "RFQ, not sure",
            "RFQ, not the RFQ",
            "RFQ, not a request for quotation",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        1,
        &[
            "SOW, not an MSA",
            "SOW, not a contract",
            "a SOW, not an SLA",
            "work order, not a master services agreement",
        ],
        &[
            "SOW, not SOW",
            "SOW, not a statement of work",
            "SOW, not a work order",
            "SOW, not sure",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        4,
        &[
            "right to audit, not an attestation",
            "right to audit, not the NDA",
            "audit clause, not a questionnaire",
            "right to audit, not a certificate",
        ],
        &[
            "right to audit, not the right to audit",
            "right to audit, not an audit right",
            "right to audit, not sure",
            "right to audit, not an audit clause",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        5,
        &[
            "processor, not a controller",
            "processor, not the data controller",
            "processor, not a sub-processor",
            "processor, not an owner",
        ],
        &[
            "processor, not a processor",
            "processor, not the data processor",
            "processor, not sure",
            "processor, not a data processor",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        6,
        &[
            "controller, not a processor",
            "controller, not a joint controller",
            "controller, not the data processor",
            "controller, not an owner",
        ],
        &[
            "controller, not a controller",
            "controller, not data controller",
            "controller, not sure",
            "controller, not the controller",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        7,
        &[
            "legal hold, not retention",
            "legal hold, not a retention policy",
            "legal hold, not a backup",
            "legal hold, not e-discovery",
        ],
        &[
            "legal hold, not a legal hold",
            "legal hold, not the legal hold",
            "legal hold, not sure",
            "legal hold, not a litigation hold",
        ],
    );
    box_trial(
        &module(),
        "09-onboard-the-vendor",
        8,
        &[
            "attestation, not a questionnaire",
            "attestation, not the right to audit",
            "attestation, not an NDA",
            "attestation, not an acknowledgement",
        ],
        &[
            "attestation, not an attestation",
            "attestation, not a certificate",
            "attestation, not sure",
            "attestation, not an audit report",
        ],
    );
}

/// Tidy: closed wrong-option contrasts, not a bare "not" reason (onboard), or the
/// residual noted in the whole-module re-review. Listed per box.
#[test]
fn incident_file_residual_trials() {
    box_trial(
        &module(),
        "12-incident-file",
        2,
        &[
            "no, it was altered",
            "no, it has been tampered with",
            "no, they've changed",
            "no, the files differ",
            "no, the file was modified",
            "no, it's been corrupted",
            "no, the hashes differ",
        ],
        &[
            "no, it matches",
            "no, they're the same",
            "no, the hashes are the same",
            "no, the file was fine",
            "no, they've matched",
        ],
    );
    box_trial(
        &module(),
        "12-incident-file",
        6,
        &[
            "NDB, not the Privacy Act",
            "the OAIC, not the GDPR",
            "NDB, not ASD",
        ],
        &[
            "NDB, not the NDB",
            "NDB, not the notifiable data breaches scheme",
            "NDB, not sure",
        ],
    );
}

/// Tidy: closed wrong-option contrasts, not a bare "not" reason (onboard), or the
/// residual noted in the whole-module re-review. Listed per box.
#[test]
fn assurance_plan_nobody_trials() {
    box_trial(
        &module(),
        "09-assurance-plan",
        1,
        &["passive, nobody knows", "passive, no one is told"],
        &["active, nobody knows"],
    );
    box_trial(
        &module(),
        "09-assurance-plan",
        4,
        &[
            "adversary, nobody knows who",
            "adversary, no one knows who",
            "adversary, none of them know",
            "attacker, neither knows",
        ],
        &["defender, nobody knows who"],
    );
    box_trial(
        &module(),
        "09-assurance-plan",
        0,
        &["unknown, nobody gets the layout"],
        &["known, nobody gets the layout"],
    );
}

/// Tidy: closed wrong-option contrasts, not a bare "not" reason (onboard), or the
/// residual noted in the whole-module re-review. Listed per box.
#[test]
fn pbq_logs_directory_line_trials() {
    box_trial(
        &module(),
        "05-pbq-logs",
        3,
        &[
            "01:16:45, the directory line",
            "01:16:45, the dir.log entry",
            "01:16:45",
        ],
        &["01:12:45, the directory line", "01:16:45, not 01:16"],
    );
}

/// Tidy: closed wrong-option contrasts, not a bare "not" reason (onboard), or the
/// residual noted in the whole-module re-review. Listed per box.
#[test]
fn business_case_standard_prefix_trials() {
    box_trial(
        &module(),
        "09-business-case",
        6,
        &[
            "SOP, not a standard",
            "runbook, not a standard",
            "SOP, not standards",
            "runbook, not a policy",
            "SOP, not a playbook",
        ],
        &[
            "runbook, not a standard operating procedure",
            "SOP, not a standard operating procedure",
            "runbook, not an SOP",
            "SOP, not the standard operating procedure",
            "runbook, not a standard operating procedure (SOP)",
        ],
    );
}
