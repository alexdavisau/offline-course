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
    ];
    let counts = sp_choice::assert_choice_keys(&m, want);
    // Incidents and investigations has twenty-four items, six of each;
    // Governance and risk fifteen, four each of a to c and three of d;
    // Third parties and compliance twenty-one, five each of a to c and six
    // of d, which brings the part back to even.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 15),
            ("b".to_string(), 15),
            ("c".to_string(), 15),
            ("d".to_string(), 15)
        ]
    );
}

#[test]
fn part_4_correct_option_is_never_the_longest() {
    sp_choice::assert_never_longest(&module(), 60);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either. Incidents and
/// investigations: 1 of 24; Governance and risk: 2 of 15; Third parties
/// and compliance: 2 of 21.
#[test]
fn part_4_correct_option_is_rarely_the_shortest() {
    sp_choice::assert_rarely_shortest(&module(), 3);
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
        ],
        &[
            "eradication",
            "eradication phase",
            "containment",
            "lessons learned",
            "post-incident",
            "preparation",
        ],
    );
}

/// Box 3: the hashes differ in the second line's second group, so no.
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
        ],
        &[
            "incident report",
            "lessons learned",
            "RCA",
            "root cause analysis",
            "after-action report",
            "the report",
            "post-mortem",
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
        ],
    );
}

/// Box 6, the judgement the lessons didn't ask: with insurance Larkspur
/// still pays the $60,000 excess per flood (ALE 15,000), so the insurance's
/// value is 20,000 - 15,000 - 5,500 = -500 a year against the racks' 9,000.
/// The insurance is the cheaper buy ($5,500 against $6,000), and leaving
/// the excess out gives it 14,500, so both shortcuts point the wrong way.
/// The racks pass, with a comparison after them; insurance (for either
/// shortcut's reason), both, neither and either-or fail. A tail that names
/// the insurance after a separator must say something true of it ("loses
/// money", "is worth -500", "is cheaper"), so "racks, insurance is better"
/// and "racks; insurance is the better value" fail; an amount after "is",
/// "worth" or "gives" must be negative, so the excess-forgotten 14,500
/// fails there too.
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
            "the racks, the insurance loses $500",
            "racks, insurance loses money",
            "racks - insurance is negative",
            "the racks, insurance is worth less",
            "the racks win",
            "definitely the racks",
            "racks, insurance would lose money",
            "racks, insurance is worth -$500",
            "racks, insurance gives -500",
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
            "racks, insurance is worth more",
            "racks, insurance would be better",
            "racks, insurance has more value",
            "definitely the insurance",
            "racks, insurance is worth 14,500",
            "racks, insurance is 14,500",
            "racks, insurance gives 14500",
            "racks, insurance only saves 14,500",
            "racks, insurance saves only 14,500",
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
/// the fee") or in words ("nothing owed", "not owed"). Kenji's 10% (the
/// announced maintenance counted), the 25% tier, any other amount and an
/// either-or fail.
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
/// Bay's 90-day deletion. Retention, restriction, backups, e-discovery
/// and "hold" alone fail.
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
            "put a legal hold on them",
            "place a legal hold on the records",
            "apply a litigation hold",
            "a legal hold notice",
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
