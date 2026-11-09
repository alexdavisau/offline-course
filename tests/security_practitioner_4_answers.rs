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
    ];
    let counts = sp_choice::assert_choice_keys(&m, want);
    // Incidents and investigations has twenty-four items: six of each.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 6),
            ("b".to_string(), 6),
            ("c".to_string(), 6),
            ("d".to_string(), 6)
        ]
    );
}

#[test]
fn part_4_correct_option_is_never_the_longest() {
    sp_choice::assert_never_longest(&module(), 24);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either. Incidents and
/// investigations: 1 of 24.
#[test]
fn part_4_correct_option_is_rarely_the_shortest() {
    sp_choice::assert_rarely_shortest(&module(), 1);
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
