//! Security Practitioner's typed answers (course plan section 31, item 8;
//! AUTHORING section 13): every word (W) and number (N) check accepts its
//! listed variants, a lead-in and a reason after it, and rejects the likely
//! wrong answers. Each case is graded by the lesson's real check, read from
//! `modules/security-practitioner-*`.

use std::path::Path;
use trainer::check::{run_check, CheckContext, CheckSpec};
use trainer::module::{load_module, Lesson, Module};

fn module(id: &str) -> Module {
    load_module(Path::new("modules").join(id).as_path())
        .unwrap_or_else(|e| panic!("{id} loads: {e:?}"))
}

fn lesson<'a>(m: &'a Module, dir: &str) -> &'a Lesson {
    m.lessons()
        .find(|l| l.lesson_dir == dir)
        .unwrap_or_else(|| panic!("{dir} missing"))
}

/// Grades `input` in `lesson` (an `answer` check), or in box `item` of an
/// `answers` check with every other box empty.
fn passes(m: &Module, dir: &str, item: Option<usize>, input: &str) -> bool {
    let l = lesson(m, dir);
    let tmp = tempfile::tempdir().unwrap();
    match (item, &l.check) {
        (None, _) => {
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
        (Some(i), CheckSpec::Answers { items }) => {
            let mut boxes = vec![String::new(); items.len()];
            boxes[i] = input.to_string();
            let ctx = CheckContext {
                module_dir: &m.root,
                lesson_dir: &l.dir,
                work_dir: tmp.path(),
                answer: None,
                answers: Some(&boxes),
                nvim_lesson: false,
                exec: trainer::check::exec::default_exec(),
            };
            run_check(&l.check, &ctx).criteria.unwrap()[i].passed
        }
        (Some(_), _) => panic!("{dir} isn't an answers lesson"),
    }
}

fn trial(m: &Module, dir: &str, item: Option<usize>, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(passes(m, dir, item, a), "{dir} {item:?}: {a:?} should pass");
    }
    for a in fail {
        assert!(
            !passes(m, dir, item, a),
            "{dir} {item:?}: {a:?} should fail"
        );
    }
}

const CH1: &str = "01-controls-and-change";
const CH2: &str = "02-hashes-salts-and-macs";
const CH3: &str = "03-keys-and-certificates";
const CH4: &str = "04-threats-and-where-they-come-from";
const CH5: &str = "05-weaknesses-and-attack-surfaces";

#[test]
fn part_1_chapter_1_answers() {
    let m = module("security-practitioner-1");
    assert!(m
        .lessons()
        .all(|l| [CH1, CH2, CH3, CH4, CH5].contains(&l.chapter_dir.as_str())));

    // impact-analysis: N(5; a whole number).
    trial(
        &m,
        "04-impact-analysis",
        None,
        &["5", "five", "5 systems", "5.0", "Five systems."],
        &["6", "7", "4", "5 or 6", ""],
    );

    // document-the-change: W(tls_min | tls min | tls_min setting |
    // minimum tls | tls minimum).
    trial(
        &m,
        "07-document-the-change",
        None,
        &[
            "tls_min",
            "TLS_MIN",
            "tls min",
            "tls-min",
            "tls minimum",
            "minimum TLS",
            "the tls_min setting",
            "the minimum TLS version",
            "`tls_min`",
            "It's tls_min",
            "I think it's tls_min.",
            "tls_min = 1.2",
            "tls_min changed from 1.0 to 1.2",
            "tls_min, because it appears with - and +",
            "tls_min (it went from 1.0 to 1.2)",
            "tls_min because the minimum was raised",
            "tls_min 1.2",
            "tls_min: 1.0 to 1.2",
            "tls_min to 1.2",
            "tls_min_version",
            "minimum TLS version 1.2",
            "tls_min, from 1.0 to 1.2",
            "tls_min from 1.0 to 1.2",
            "tls_min 1.0 -> 1.2",
            "tls_min as their minimum was raised",
        ],
        &[
            "1.2",
            "1.0",
            "tls",
            "TLS version",
            "tls_max",
            "site",
            "port",
            "retry",
            "backup_hour",
            "tls_min and port",
            "not tls_min",
            "tls_min = 1.2, port = 443",
            "tls_min from 1.0 to 1.2 and port to 8443",
            "tls_min changed and so did port",
            "tls_min = high",
        ],
    );

    // the-friday-change, final question: W(handheld scanners | scanners |
    // the scanners | scanner | the handheld scanners | handhelds).
    trial(
        &m,
        "08-the-friday-change",
        None,
        &[
            "handheld scanners",
            "scanners",
            "the scanners",
            "scanner",
            "the handheld scanners",
            "handhelds",
            "the handhelds",
            "Scanners.",
            "all the scanners",
            "the 180 scanners",
            "the scanners at the depots",
            "It's the handheld scanners",
            "the scanners, because their firmware only speaks TLS 1.0",
            "scanners since the firmware is old",
            "the scanners (firmware)",
            "the depot scanners",
            "depot scanners",
            "the warehouse scanners",
            "hand-held scanners",
            "hand held scanners",
            "the barcode scanners",
            "handheld devices",
            "scanner devices",
            "the handheld scanner devices",
            "the scanners at depots",
            "the scanners as their firmware is old",
        ],
        &[
            "the tracking app",
            "the tracking site",
            "the customer app",
            "the API",
            "printers",
            "cold-room controllers",
            "TLS 1.0",
            "firmware",
            "the scanners and the app",
            "the test scanner",
            "not the scanners",
            "the scanners' firmware",
            "",
        ],
    );

    // change-review, the project's seven boxes.
    let p = "09-change-review";
    trial(
        &m,
        p,
        Some(0),
        &[
            "backout plan",
            "a backout plan",
            "rollback plan",
            "back-out plan",
            "backout",
            "rollback",
            "roll back plan",
            "a way back",
            "Backout plan.",
            "It's the backout plan",
            "a backout plan, because rollback says none",
            "a tested backout plan",
            "the backout plan is missing",
            "backout procedure",
            "rollback steps",
        ],
        &[
            "testing", "approval", "backup", "a backup", "the date", "tested",
        ],
    );
    trial(
        &m,
        p,
        Some(1),
        &[
            "normal",
            "a normal change",
            "normal change",
            "Normal.",
            "It's a normal change",
            "normal, because it isn't pre-approved",
        ],
        &["standard", "emergency", "a standard change", "not normal"],
    );
    trial(
        &m,
        p,
        Some(2),
        &[
            "change advisory board",
            "the change advisory board",
            "CAB",
            "the CAB",
            "hugo",
            "Hugo Brandt",
            "Hugo's board",
            "Hugo’s board",
            "the board",
            "the change advisory board (CAB)",
            "the CAB, since it's a normal change",
            "CAB, chaired by Hugo",
            "the board, chaired by Hugo",
            "Hugo, the IT service manager",
            "Hugo's CAB",
            "Hugo Brandt's board",
            "the change board",
            "change approval board",
            "change control board",
            "Hugo and the CAB",
        ],
        &[
            "sam",
            "tom",
            "the vendor",
            "nobody",
            "the database vendor",
            "hugo and sam",
            "the board of directors",
        ],
    );
    trial(
        &m,
        p,
        Some(3),
        &["2", "two", "2 systems", "2.0"],
        &["1", "3", "4"],
    );
    trial(
        &m,
        p,
        Some(4),
        &[
            "directive",
            "a directive control",
            "Directive.",
            "It's directive",
            "directive, because it tells staff what to do",
            "a directive sign",
            "directive type",
        ],
        &[
            "deterrent",
            "preventive",
            "detective",
            "compensating",
            "managerial",
        ],
    );
    trial(
        &m,
        p,
        Some(5),
        &[
            "network diagram",
            "diagram",
            "diagrams",
            "the network diagram",
            "architecture diagram",
            "the system diagram",
            "the network diagram, since the server moves",
        ],
        &[
            "policy",
            "the change request",
            "the SOP",
            "the backout plan",
        ],
    );
    trial(
        &m,
        p,
        Some(6),
        &[
            "application restart",
            "application",
            "app restart",
            "restart the application",
            "an application restart",
            "application restart, because only the app changed",
            "restart the booking app",
            "restart the booking application",
            "application restart only",
            "application restart, not a service restart",
        ],
        &[
            "service restart",
            "reboot",
            "restart the server",
            "a full restart",
        ],
    );
}

/// The choice lessons' correct letters, spread over a to d across the
/// chapter (course plan section 26).
#[test]
fn part_1_chapter_1_choice_keys() {
    let m = module("security-practitioner-1");
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter(|l| l.chapter_dir == CH1)
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let want = [
        ("01-control-categories", "c"),
        ("02-control-types", "b"),
        ("03-change-approval", "d"),
        ("05-backout-or-fail-forward", "a"),
        ("06-technical-implications", "c"),
    ];
    assert_eq!(keys.len(), want.len());
    for ((dir, key), (wdir, wkey)) in keys.iter().zip(want) {
        assert_eq!(dir, wdir);
        assert_eq!(key, &vec![wkey.to_string()], "{dir}");
    }
}

#[test]
fn part_1_chapter_2_answers() {
    let m = module("security-practitioner-1");

    // python-for-crypto: N(5; a whole number).
    trial(
        &m,
        "01-python-for-crypto",
        None,
        &["5", "five", "5 bytes", "5.0", "Five bytes"],
        &["4", "6", "8", "4 or 5", ""],
    );

    // key-stretching: N(100000; a whole number).
    trial(
        &m,
        "07-key-stretching",
        None,
        &[
            "100000",
            "100,000",
            "1e5",
            "100000 guesses",
            "about 100,000",
            "100000.0",
        ],
        &[
            "10000000000",
            "1000000000000000",
            "1000000",
            "10000",
            "100",
            "",
        ],
    );
}

/// Chapter 2's choice lessons: the correct letters, with chapter 1's, spread
/// a, b, c and d twice each over the first two chapters (course plan
/// section 26).
#[test]
fn part_1_chapter_2_choice_keys() {
    let m = module("security-practitioner-1");
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter(|l| l.chapter_dir == CH2)
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let want = [
        ("03-collisions", "d"),
        ("05-salts", "b"),
        ("10-encoding-is-not-encryption", "a"),
    ];
    assert_eq!(keys.len(), want.len());
    for ((dir, key), (wdir, wkey)) in keys.iter().zip(want) {
        assert_eq!(dir, wdir);
        assert_eq!(key, &vec![wkey.to_string()], "{dir}");
    }
    let mut counts = std::collections::BTreeMap::new();
    for l in m
        .lessons()
        .filter(|l| [CH1, CH2].contains(&l.chapter_dir.as_str()))
    {
        for k in l.check.choice_key().unwrap_or_default() {
            *counts.entry(k).or_insert(0) += 1;
        }
    }
    let spread: Vec<(String, i32)> = counts.into_iter().collect();
    assert_eq!(
        spread,
        [("a", 2), ("b", 2), ("c", 2), ("d", 2)].map(|(k, n)| (k.to_string(), n))
    );
}

#[test]
fn part_1_chapter_3_answers() {
    let m = module("security-practitioner-1");

    // read-a-certificate: U(dock.syd.larkspur-freight.example; also dock.syd).
    trial(
        &m,
        "09-read-a-certificate",
        None,
        &[
            "dock.syd.larkspur-freight.example",
            "dock.syd",
            "DOCK.SYD",
            "Dock.Syd.Larkspur-Freight.Example",
            "dock.syd.larkspur-freight.example.",
            "`dock.syd`",
            "the host dock.syd",
            "host dock.syd.larkspur-freight.example",
            "the dock.syd host",
            "It's dock.syd",
            "I think it's dock.syd.larkspur-freight.example",
            "dock.syd, because the wildcard covers one label",
            "dock.syd (two labels)",
            "dock.syd isn't covered",
            "dock.syd since it has two labels",
            "dock.syd — it has two labels",
        ],
        &[
            "track.larkspur-freight.example",
            "api.larkspur-freight.example",
            "larkspur-freight.example",
            "track",
            "api",
            "dock",
            "syd",
            "syd.larkspur-freight.example",
            "*.larkspur-freight.example",
            "dock.syd.larkspur-freight",
            "dock.syd and api",
            "dock.syd, api",
            "dock.syd.example",
            "",
        ],
    );

    // certificate-check, the project's six boxes and the stretch.
    let p = "11-certificate-check";
    trial(
        &m,
        p,
        Some(0),
        &[
            "booking",
            "Booking",
            "booking.larkspur-freight.example",
            "the booking server",
            "the server booking",
            "It's booking",
            "booking, because it expired on 2026-10-28",
            "booking (Not After 2026-10-28)",
            "booking since its Not After has passed",
            "booking's certificate",
            "the booking certificate",
            "booking's",
            "booking.larkspur-freight.example's certificate",
        ],
        &[
            "track",
            "legacy-ftp",
            "cold.syd",
            "book",
            "booking and track",
            "2026-10-28",
            "",
        ],
    );
    trial(
        &m,
        p,
        Some(1),
        &[
            "legacy-ftp",
            "legacy-ftp.larkspur-freight.example",
            "the legacy-ftp server",
            "It's legacy-ftp",
            "legacy-ftp, because its issuer is itself",
            "LEGACY-FTP",
        ],
        &[
            "legacy",
            "ftp",
            "Tallowood Root CA",
            "the root",
            "track",
            "booking",
            "legacy-ftp and the root",
        ],
    );
    trial(
        &m,
        p,
        Some(2),
        &[
            "cold.syd",
            "cold.syd.larkspur-freight.example",
            "the cold.syd server",
            "host cold.syd",
            "cold.syd (two labels in front of the domain)",
            "cold.syd's certificate",
            "It's cold.syd, as the wildcard covers one label",
        ],
        &[
            "cold",
            "the cold server",
            "cold's certificate",
            "syd",
            "dock.syd",
            "track",
            "larkspur-freight.example",
            "syd.larkspur-freight.example",
        ],
    );
    trial(
        &m,
        p,
        Some(3),
        &[
            "track",
            "track.larkspur-freight.example",
            "the track server",
            "It's track",
            "track, because RSA 1024 is too short",
            "track (RSA 1024)",
            "track's",
            "track's cert",
        ],
        &[
            "cold.syd",
            "booking",
            "legacy-ftp",
            "RSA 1024",
            "1024",
            "track and cold.syd",
        ],
    );
    trial(
        &m,
        p,
        Some(4),
        &[
            "OCSP",
            "ocsp",
            "an OCSP check",
            "OCSP query",
            "an OCSP request",
            "OCSP stapling",
            "Online Certificate Status Protocol",
            "the online certificate status protocol",
            "OCSP (online certificate status protocol)",
            "It's OCSP",
            "OCSP, because a CRL could be days old",
            "using OCSP",
            "by OCSP",
            "via an OCSP query",
            "OCSP, not a CRL",
        ],
        &[
            "CRL",
            "a CRL",
            "certificate revocation list",
            "the expiry date",
            "OCSP or CRL",
            "using a CRL",
            "OCSP, not CRL, maybe both",
            "check the chain",
            "",
        ],
    );
    trial(
        &m,
        p,
        Some(5),
        &[
            "CSR",
            "a CSR",
            "the CSR",
            "certificate signing request",
            "a certificate signing request",
            "the CSR file",
            "track.csr",
            "a CSR with the public key and names",
            "a CSR with his new public key",
            "CSR (certificate signing request)",
            "It's a CSR",
            "a CSR, because the private key stays on the server",
            "certificate request",
            "a certificate request",
            "signing request",
            "the signing request",
            "the .csr file",
        ],
        &[
            "the private key",
            "the public key",
            "both keys",
            "CSR and private key",
            "the CSR and the private key",
            "a certificate",
            "track.key",
            "a request",
            "",
        ],
    );
    trial(
        &m,
        p,
        Some(6),
        &["3", "three", "3 certificates", "Three."],
        &["2", "4", "1"],
    );
}

/// Chapter 3's choice lessons: the correct letters, spread over a to d
/// across the chapter, and the module so far stays within one of even
/// (course plan section 26; controller's ruling 2 for this chapter).
#[test]
fn part_1_chapter_3_choice_keys() {
    let m = module("security-practitioner-1");
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter(|l| l.chapter_dir == CH3)
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let want = [
        ("01-algorithms-and-key-lengths", "c"),
        ("03-hybrid-encryption", "a"),
        ("05-encryption-levels", "d"),
        ("06-key-storage", "b"),
        ("07-pki-and-trust", "d"),
        ("08-csr", "c"),
        ("10-revocation", "a"),
    ];
    assert_eq!(keys.len(), want.len());
    for ((dir, key), (wdir, wkey)) in keys.iter().zip(want) {
        assert_eq!(dir, wdir);
        assert_eq!(key, &vec![wkey.to_string()], "{dir}");
    }
    let mut counts = std::collections::BTreeMap::new();
    for l in m
        .lessons()
        .filter(|l| [CH1, CH2, CH3].contains(&l.chapter_dir.as_str()))
    {
        for k in l.check.choice_key().unwrap_or_default() {
            *counts.entry(k).or_insert(0) += 1;
        }
    }
    let spread: Vec<(String, i32)> = counts.into_iter().collect();
    assert_eq!(
        spread,
        [("a", 4), ("b", 3), ("c", 4), ("d", 4)].map(|(k, n)| (k.to_string(), n))
    );
}

#[test]
fn part_1_chapter_4_answers() {
    let m = module("security-practitioner-1");

    // network-and-remote-vectors: U(dock-pc-07; RDP on 3389 open to the
    // internet), from a printed exposure list of four hosts.
    trial(
        &m,
        "07-network-and-remote-vectors",
        None,
        &[
            "dock-pc-07",
            "DOCK-PC-07",
            "Dock-PC-07",
            "dock pc 07",
            "dock-pc-7",
            "dock-pc-07.",
            "`dock-pc-07`",
            "dock-pc-07.larkspur-freight.example",
            "192.0.2.47",
            "dock-pc-07 (192.0.2.47)",
            "the host dock-pc-07",
            "host dock-pc-07",
            "the PC dock-pc-07",
            "the dock-pc-07 host",
            "dock-pc-07's RDP",
            "It's dock-pc-07",
            "it's dock-pc-07",
            "I think it's dock-pc-07",
            "I'd say dock-pc-07",
            "The answer is dock-pc-07",
            "dock-pc-07, because RDP is open to the internet",
            "dock-pc-07 because RDP is open to the internet",
            "dock-pc-07 with RDP on 3389",
            "dock-pc-07 with RDP open to the internet",
            "dock-pc-07 on 3389",
            "dock-pc-07 running RDP",
            "dock-pc-07 exposing remote desktop",
            "dock-pc-07 (RDP)",
            "dock-pc-07: RDP open, password only",
            "dock-pc-07 — remote desktop straight to the internet",
            "dock-pc-07, RDP on 3389",
            "dock-pc-07 since it's a staff PC",
            "dock-pc-07 as it was never meant to face the internet",
            "dock-pc-07 is the riskiest",
            "dock-pc-07 is the riskiest exposure",
            "dock-pc-07, the dock office PC",
            "dock-pc-07, password-only RDP",
            "dock-pc-07: open RDP",
            "dock-pc-07 - open to the internet",
            "dock-pc-07, exposed RDP",
            "dock-pc-07, internet-facing RDP",
            "dock-pc-07 RDP open to internet",
            "dock-pc-07 3389",
            "dock-pc-07 remote desktop on 3389",
            "dock-pc-07, because the VPN has MFA and it doesn't",
            "dock-pc-07 since the email server is meant to be public",
            "dock-pc-07 (192.0.2.47), RDP on 3389",
            "dock-pc-07, because it has no MFA, unlike the VPN",
            "dock-pc-07 is riskier than the VPN appliance",
            "dock-pc-07 (RDP open)",
            "dock-pc-07, the one with RDP",
        ],
        &[
            "vpn-gw",
            "the VPN gateway",
            "www",
            "mail",
            "192.0.2.30",
            "192.0.2.10",
            "RDP",
            "3389",
            "port 3389",
            "remote desktop",
            "dock",
            "dock-pc",
            "dock-pc-08",
            "dock-pc-17",
            "pc-07",
            "dock-pc-07 and vpn-gw",
            "dock-pc-07, vpn-gw",
            "dock-pc-07 or vpn-gw",
            "vpn-gw, then dock-pc-07",
            "dock-pc-07, then vpn-gw",
            "dock-pc-07 & vpn-gw",
            "vpn-gw is the riskiest",
            "www is the riskiest",
            "all of them",
            "",
            // A second listed host anywhere after the name (controller's
            // ruling 6 for chapter 5).
            "dock-pc-07, the vpn-gw",
            "dock-pc-07, open vpn-gw",
            "dock-pc-07 rdp and vpn-gw",
            "dock-pc-07 3389 and vpn-gw",
            "DOCK-PC-07, the VPN-GW",
            "dock-pc-07, the www",
            "dock-pc-07, the mail server",
            "dock-pc-07 because vpn-gw is patched",
            "dock-pc-07 is riskier than vpn gw",
            "dock-pc-07 (not vpn-gw)",
            "dock-pc-07 remote desktop and www",
            "dock-pc-07 with rdp; mail too",
            "dock-pc-07, not 192.0.2.30",
            "dock-pc-07 is the riskiest, then 192.0.2.25",
            "dock-pc-07: open RDP, also vpngw",
            // A second listed asset by description (fix round 1).
            "dock-pc-07, the VPN appliance",
            "dock-pc-07, the vpn",
            "dock-pc-07 (the VPN appliance)",
            "dock-pc-07, the public website",
            "dock-pc-07; the web server",
            "dock-pc-07, the gateway",
            "dock-pc-07, and the VPN",
        ],
    );
}

/// Chapter 4's choice lessons and project items: the correct letters, each
/// item pinned, the stretch's two included. The chapter spreads a 4, b 5,
/// c 5, d 4, and the test pins the module's spread (a 8, b 8, c 9, d 8)
/// (course plan section 26; controller's ruling 2 for this chapter).
#[test]
fn part_1_chapter_4_choice_keys() {
    let m = module("security-practitioner-1");
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter(|l| l.chapter_dir == CH4)
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let want: [(&str, &[&str]); 9] = [
        ("01-threat-actors-in-depth", &["d"]),
        ("02-motivations", &["a"]),
        ("03-threat-intelligence-sources", &["c"]),
        ("04-apt", &["b"]),
        ("05-message-and-image-vectors", &["d"]),
        ("06-attachment-and-browser-vectors", &["a"]),
        ("08-supply-chain-and-endpoint-vectors", &["c"]),
        ("09-people-places-and-signals", &["b"]),
        (
            "10-name-the-vector",
            &["c", "a", "d", "b", "a", "d", "c", "b", "b,c"],
        ),
    ];
    assert_eq!(keys.len(), want.len());
    for ((dir, key), (wdir, wkey)) in keys.iter().zip(want) {
        assert_eq!(dir, wdir);
        assert_eq!(
            key,
            &wkey.iter().map(|k| k.to_string()).collect::<Vec<_>>(),
            "{dir}"
        );
    }
    let count = |chapters: &[&str]| {
        let mut counts = std::collections::BTreeMap::new();
        for l in m
            .lessons()
            .filter(|l| chapters.contains(&l.chapter_dir.as_str()))
        {
            for k in l.check.choice_key().unwrap_or_default() {
                for letter in k.split(',') {
                    *counts.entry(letter.to_string()).or_insert(0) += 1;
                }
            }
        }
        counts.into_iter().collect::<Vec<(String, i32)>>()
    };
    assert_eq!(
        count(&[CH4]),
        [("a", 4), ("b", 5), ("c", 5), ("d", 4)].map(|(k, n)| (k.to_string(), n))
    );
    assert_eq!(
        count(&[CH1, CH2, CH3, CH4]),
        [("a", 8), ("b", 8), ("c", 9), ("d", 8)].map(|(k, n)| (k.to_string(), n))
    );
}

#[test]
fn part_1_chapter_5_answers() {
    let m = module("security-practitioner-1");

    // cvss-scores: W(critical), the score 9.0 on the band's lower edge, the
    // maker's own label "High".
    trial(
        &m,
        "02-cvss-scores",
        None,
        &[
            "critical",
            "Critical",
            "CRITICAL",
            "critical.",
            "Critical band",
            "the critical band",
            "CVSS critical",
            "critical severity",
            "critical rating",
            "it's critical",
            "It is critical",
            "I'd say critical",
            "The answer is critical",
            "critical, 9.0 is in 9.0 to 10.0",
            "critical (9.0)",
            "critical because 9.0 is 9.0 or more",
            "critical, the maker's label is wrong",
            "critical: 9.0 starts the band",
            "critical - 9.0",
            "critical since the score is 9.0",
            "in the critical band",
            "it's in the critical band",
            "It's in critical",
            "the band is critical",
            "The band is critical, as 9.0 starts it",
            "critical severity band",
            "in critical",
        ],
        &[
            "high",
            "High",
            "medium",
            "low",
            "none",
            "9.0",
            "9",
            "severe",
            "crit",
            "critical or high",
            "critical, not high",
            "critical/high",
            "high or critical",
            "high, not critical",
            "critical (or high)",
            "in the high band",
            "the band is high",
            "critical, maybe high",
            "critical, though medium by the maker",
            "in the critical or high band",
            "not critical",
            "",
        ],
    );

    // prioritise-vulnerabilities: U(VULN-0193), exploited and internet-facing,
    // against a 9.8 nothing can reach, a 9.1 a firewall rule blocks, and an
    // exploited local flaw.
    trial(
        &m,
        "03-prioritise-vulnerabilities",
        None,
        &[
            "VULN-0193",
            "vuln-0193",
            "VULN 0193",
            "VULN0193",
            "VULN-193",
            "0193",
            "193",
            "VULN-0193.",
            "`VULN-0193`",
            "the finding VULN-0193",
            "It's VULN-0193",
            "I'd say VULN-0193",
            "The answer is VULN-0193",
            "VULN-0193 first",
            "VULN-0193, because attackers already use it",
            "VULN-0193 (the booking API)",
            "VULN-0193 since it's internet-facing",
            "VULN-0193: exploited and reachable from the internet",
            "VULN-0193 - the booking API takes card payments",
            "VULN-0193, exploited, internet, 8.1",
            "VULN-0193 because the 9.8 can't be reached",
            "VULN-0193, not the 9.8",
            "fix VULN-0193 first",
            "Sam should fix VULN-0193 first",
            "VULN-0193 as attackers use it",
            "VULN-0193, unlike the 9.8 it's exposed",
            "VULN-0193, then the rest",
        ],
        &[
            "VULN-0204",
            "VULN-0211",
            "VULN-0186",
            "0204",
            "211",
            "186",
            "VULN",
            "VULN-0913",
            "VULN-01930",
            "19",
            "the booking API",
            "VULN-0193 and VULN-0211",
            "VULN-0193, VULN-0211",
            "VULN-0193 or 0204",
            "VULN-0193, then VULN-0211",
            "VULN-0211, then VULN-0193",
            "VULN-0193 before VULN-0186",
            "VULN-0193 (not 0204)",
            "VULN-0193, not vuln 211",
            "VULN-0193 because 0186 is local",
            "VULN-0193 & 204",
            "fix VULN-0211 first",
            "Sam should fix VULN-0204 first",
            "VULN-0193, not 0204",
            "VULN-0193, then 0186",
            "VULN-0193 as 0211 is blocked",
            "all of them",
            "",
        ],
    );

    // ports-and-services: N(23), Telnet's clear-text remote login, against
    // SSH on 22, HTTPS on 443 and a database on localhost.
    trial(
        &m,
        "05-ports-and-services",
        None,
        &[
            "23",
            "23.",
            "port 23",
            "Port 23",
            "the port 23",
            "port number 23",
            "0.0.0.0:23",
            "23/tcp",
            "tcp 23",
            "23 (telnet)",
            "23 (Telnet)",
            "23 telnet",
            "23, telnet",
            "telnet on port 23",
            "Telnet port 23",
            "telnet, 23",
            "telnet (23)",
            "it's 23",
            "The answer is 23",
            "23, because Telnet sends passwords in clear text",
            "23 since telnet is clear text",
            "port 23: telnet",
            "TCP port 23",
            "23 / telnet",
            "23/telnet",
            "23, not ssh",
            "23 since FTP only listens locally",
            "0.0.0.0:23, telnet",
        ],
        &[
            "telnet",
            "Telnet",
            "22",
            "443",
            "5432",
            "port 22",
            "0.0.0.0:22",
            "127.0.0.1:5432",
            "2",
            "3",
            "230",
            "123",
            "23 and 5432",
            "23, 22",
            "23 or 22",
            "22 and 23",
            "23 and 22",
            "ssh",
            "21",
            "port 21",
            "127.0.0.1:21",
            "ftp",
            "23 (telnet), not 22",
            "23, not 21",
            "23 and 21",
            "23 or 21",
            "23, also 127.0.0.1:21",
            "",
        ],
    );
}

/// Chapter 5's choice lessons: the correct letters, each pinned. The chapter
/// spreads a 2, b 2, c 1, d 1, and the test pins the module's spread (a 10,
/// b 10, c 10, d 9) (course plan section 26; controller's ruling 4 for this
/// chapter).
#[test]
fn part_1_chapter_5_choice_keys() {
    let m = module("security-practitioner-1");
    let keys: Vec<(String, Vec<String>)> = m
        .lessons()
        .filter(|l| l.chapter_dir == CH5)
        .filter_map(|l| l.check.choice_key().map(|k| (l.lesson_dir.clone(), k)))
        .collect();
    let want: [(&str, &[&str]); 6] = [
        ("01-cve-and-cwe", &["b"]),
        ("04-old-and-unmanaged", &["d"]),
        ("06-race-conditions", &["a"]),
        ("07-code-weaknesses", &["c"]),
        ("09-identity-and-cloud-surfaces", &["a"]),
        ("10-device-surfaces", &["b"]),
    ];
    assert_eq!(keys.len(), want.len());
    for ((dir, key), (wdir, wkey)) in keys.iter().zip(want) {
        assert_eq!(dir, wdir);
        assert_eq!(
            key,
            &wkey.iter().map(|k| k.to_string()).collect::<Vec<_>>(),
            "{dir}"
        );
    }
    let count = |chapters: &[&str]| {
        let mut counts = std::collections::BTreeMap::new();
        for l in m
            .lessons()
            .filter(|l| chapters.contains(&l.chapter_dir.as_str()))
        {
            for k in l.check.choice_key().unwrap_or_default() {
                for letter in k.split(',') {
                    *counts.entry(letter.to_string()).or_insert(0) += 1;
                }
            }
        }
        counts.into_iter().collect::<Vec<(String, i32)>>()
    };
    assert_eq!(
        count(&[CH5]),
        [("a", 2), ("b", 2), ("c", 1), ("d", 1)].map(|(k, n)| (k.to_string(), n))
    );
    assert_eq!(
        count(&[CH1, CH2, CH3, CH4, CH5]),
        [("a", 10), ("b", 10), ("c", 10), ("d", 9)].map(|(k, n)| (k.to_string(), n))
    );
}

/// The adventure plays to every ending, one good (reached by two routes)
/// and three fatal (AUTHORING section 15; plan section
/// 31, item 6): the computed best path is the plan's, each ending's path
/// replays, and each fatal ending's "Go back" step is on that path and is
/// the scene whose choice sealed it.
#[test]
fn the_friday_change_plays_to_every_ending() {
    use trainer::story::engine::{best_path, replay};
    use trainer::story::{load_story, Ending};

    let m = module("security-practitioner-1");
    let l = lesson(&m, "08-the-friday-change");
    let s = load_story(&l.dir).unwrap_or_else(|e| panic!("{e:?}"));
    let p = |ids: &[&str]| ids.iter().map(|i| i.to_string()).collect::<Vec<_>>();

    let best = p(&[
        "start",
        "request",
        "depmap",
        "staging",
        "ask-ben",
        "backout",
        "rescheduled",
    ]);
    assert_eq!(best_path(&s).unwrap(), best);

    let endings = [
        (best.clone(), Ending::Good, None),
        (
            p(&[
                "start",
                "hugo",
                "emergency",
                "depmap",
                "ana",
                "ask-ben",
                "same-night",
                "backout",
                "rescheduled",
            ]),
            Ending::Good,
            None,
        ),
        (p(&["start", "push-now"]), Ending::Fatal, Some("start")),
        (
            p(&[
                "start", "request", "depmap", "staging", "ask-ben", "backout", "tonight",
            ]),
            Ending::Fatal,
            Some("backout"),
        ),
        (
            p(&[
                "start",
                "request",
                "depmap",
                "staging",
                "fail-forward-blind",
            ]),
            Ending::Fatal,
            Some("staging"),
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
    // The good ending rests on the fact the final question asks about.
    let st = replay(&s, &best).unwrap();
    assert!(st.facts.contains(&"legacy-firmware".to_string()));
}
