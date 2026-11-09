//! Security Practitioner, part 3's choice keys (course plan section 31, item
//! 8; AUTHORING section 13): each choice lesson's right letters, spread
//! evenly over a to d, the right option never the longest, and strictly the
//! shortest in at most a third of each chapter's items; and every typed
//! answer and project box accepting its listed variants, a lead-in and a
//! reason, and rejecting the likely wrong answers, graded by the lesson's
//! real check. Read from `modules/security-practitioner-3`.

#[path = "support/sp_choice.rs"]
mod sp_choice;

use trainer::module::Module;

fn passes(m: &Module, dir: &str, input: &str) -> bool {
    sp_choice::passes(m, dir, None, input)
}

fn trial(m: &Module, dir: &str, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(passes(m, dir, a), "{dir}: {a:?} should pass");
    }
    for a in fail {
        assert!(!passes(m, dir, a), "{dir}: {a:?} should fail");
    }
}

fn box_trial(m: &Module, dir: &str, item: usize, pass: &[&str], fail: &[&str]) {
    for a in pass {
        assert!(
            sp_choice::passes(m, dir, Some(item), a),
            "{dir} box {}: {a:?} should pass",
            item + 1
        );
    }
    for a in fail {
        assert!(
            !sp_choice::passes(m, dir, Some(item), a),
            "{dir} box {}: {a:?} should fail",
            item + 1
        );
    }
}

fn module() -> Module {
    sp_choice::module("security-practitioner-3")
}

#[test]
fn part_3_choice_keys() {
    let m = module();
    let want: &[(&str, &[&str])] = &[
        ("01-hardening-baselines", &["c", "a"]),
        ("04-application-control", &["d", "b"]),
        ("05-deception", &["b", "d", "a"]),
        ("07-ids-and-ips", &["c", "d"]),
        ("08-firewall-types", &["a", "c", "b"]),
        ("09-endpoint-and-nac", &["d", "b"]),
        ("10-os-security", &["a", "c"]),
        ("01-input-validation", &["a", "c"]),
        ("04-code-assurance", &["b", "d", "a"]),
        ("05-email-authentication", &["d", "b"]),
        ("08-dlp-patterns", &["c", "a", "b"]),
        ("01-asset-life-cycle-ops", &["c", "a", "d"]),
        ("03-finding-vulnerabilities", &["b", "d", "a"]),
        ("04-false-positives", &["c", "b"]),
        ("06-remediate-and-verify", &["d", "a", "c"]),
        ("08-reporting-and-disclosure", &["b", "c"]),
        ("01-what-to-monitor", &["b", "d", "c"]),
        ("02-monitoring-activities", &["b", "d", "a"]),
        ("05-flows-and-snmp", &["c", "a", "a"]),
        ("07-alert-tuning", &["d", "b", "c"]),
        ("01-why-automate", &["b", "d", "a"]),
        ("03-guardrails-and-risks", &["c", "a", "d"]),
        ("05-ci-cd-security", &["d", "b", "c"]),
        ("06-ai-in-operations", &["a", "c", "b"]),
        ("01-identity-proofing", &["c", "a", "d"]),
        ("02-federation-and-sso", &["b", "d", "c"]),
        ("04-account-types", &["a", "c", "b"]),
        ("05-mfa-methods", &["d", "b", "c"]),
        ("07-more-access-models", &["c", "d", "a"]),
        ("08-password-policy", &["d", "a", "b"]),
    ];
    let counts = sp_choice::assert_choice_keys(&m, want);
    // Hardening and containment has sixteen items: four of each.
    // Protecting apps and email has ten: a 3, b 3, c 2, d 2. Assets and
    // vulnerabilities has thirteen: a 3, b 3, c 4, d 3. Monitoring has twelve:
    // three of each. Automation and orchestration has twelve: three of each.
    // Identity and access has eighteen: a 4, b 4, c 5, d 5. The part is within one of even, which sp_choice checks too.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 20),
            ("b".to_string(), 20),
            ("c".to_string(), 21),
            ("d".to_string(), 20)
        ]
    );
}

#[test]
fn part_3_correct_option_is_never_the_longest() {
    sp_choice::assert_never_longest(&module(), 81);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either.
#[test]
fn part_3_correct_option_is_rarely_the_shortest() {
    sp_choice::assert_rarely_shortest(&module(), 6);
}

/// secure-cookies: U(prefs), the only cookie without HttpOnly. cart (no
/// Secure) is the tempting trap; two names, none and all fail.
#[test]
fn secure_cookies_answer() {
    trial(
        &module(),
        "03-secure-cookies",
        &[
            "prefs",
            "Prefs",
            "PREFS.",
            "`prefs`",
            "\"prefs\"",
            "the prefs cookie",
            "prefs cookie",
            "cookie prefs",
            "prefs=units-km",
            "it's prefs",
            "It’s prefs",
            "I think it's prefs",
            "the prefs one",
            "prefs, because it has no HttpOnly",
            "prefs because it lacks HttpOnly",
            "prefs - no HttpOnly",
            "prefs (no HttpOnly flag)",
            "prefs: it isn't HttpOnly",
            "prefs, as it's missing HttpOnly",
            "only prefs",
            "prefs only",
            "just prefs",
        ],
        &[
            "sid",
            "cart",
            "the cart cookie",
            "cart, because it has no Secure",
            "prefs and cart",
            "prefs, cart",
            "prefs or cart",
            "sid and prefs",
            "none",
            "none of them",
            "all of them",
            "all three",
            "HttpOnly",
            "Secure",
            "preferences",
            "pref",
            "",
        ],
    );
}

/// read-dns-records: under p=none the record asks for nothing to be done
/// (delivered, reported). Quarantine, reject, spam and the SPF results fail.
/// The chapter 14 re-review's N3 forms pass (filler words before the verb,
/// "the receiver sends a report", "then report it"), and N2's "so" clause
/// must say delivered or reported. Not closed, as accepted residuals: a
/// rival after a continuation word ("deliver it and the receiver sends a
/// report and quarantines it", "deliver it and then report it and reject
/// it"), "nothing, that is quarantined" and "nothing, it is delivered to
/// spam". Fix round 1 lets "the receiver" follow "so" and filler words follow
/// "it's" and "they're".
#[test]
fn read_dns_records_answer() {
    trial(
        &module(),
        "06-read-dns-records",
        &[
            "none",
            "None.",
            "p=none",
            "p = none",
            "nothing",
            "Nothing at all",
            "nothing special",
            "no action",
            "take no action",
            "do nothing",
            "deliver it",
            "deliver it as usual",
            "deliver them normally",
            "just deliver it",
            "delivered as normal",
            "it's delivered as usual",
            "it gets delivered",
            "deliver it and report it",
            "deliver it as usual and report it",
            "nothing: deliver it as usual and report it",
            "nothing, just report it",
            "nothing - deliver it",
            "nothing; it's delivered",
            "none, only report",
            "just report",
            "report only",
            "monitor only",
            "monitoring",
            "let it through",
            "treat it as normal",
            "it's nothing",
            "Nothing, because the policy is p=none",
            "nothing since p=none only reports",
            "deliver it, as p=none asks for no action",
            "nothing (p=none)",
            "deliver it, but report the failure",
            "deliver it and send a report",
            "no action, just send aggregate reports",
            "nothing, only include it in the rua report",
            "nothing - p=none is monitoring only",
            "accept it",
            "deliver the reminders",
            "no action is taken",
            "No action is taken.",
            "deliver it and then send a report",
            "deliver it, then send a report",
            "nothing, and it's still delivered",
            "nothing, it's only p=none",
            "nothing, it just gets reported",
            "deliver it, and the receiver reports it",
            "nothing, but the policy may change",
            "no action, and they are still delivered",
            "nothing, they all get delivered",
            "nothing, it is simply reported",
            "deliver it and the receiver sends a report",
            "deliver it and then report it",
            "deliver it, then report it",
            "nothing, they are also delivered",
            "nothing, it's just reported",
            "deliver it, and the receiver sends a report",
            "nothing, so it's delivered",
            "nothing, so it is only reported",
            "nothing so they all get delivered",
            "nothing, so the receiver reports it",
            "nothing, it's simply delivered",
            "nothing, they're all delivered",
            "nothing, it's simply reported, because p=none",
        ],
        &[
            "quarantine",
            "quarantine it",
            "reject",
            "reject it",
            "spam",
            "the spam folder",
            "put it in spam",
            "junk",
            "deliver it to spam",
            "deliver it to junk",
            "deliver it, but in spam",
            "softfail",
            "soft fail",
            "fail",
            "mark it as suspect",
            "nothing is checked",
            "no",
            "deliver it or quarantine it",
            "nothing, so the receiver quarantines it",
            "nothing, it's simply rejected",
            "nothing, they're all quarantined",
            "nothing or quarantine",
            "nothing and quarantine",
            "deliver it but quarantine it",
            "nothing, then reject",
            "nothing, then quarantine",
            "nothing, but send it to spam",
            "nothing then quarantine",
            "no action is taken and it is quarantined",
            "nothing and it is quarantined",
            "nothing, it is quarantined",
            "nothing, and dmarc quarantines it",
            "nothing, then the receiver quarantines it",
            "nothing, and the receiver quarantines it",
            "nothing, and the message is quarantined",
            "nothing, so it is rejected",
            "nothing so it is rejected",
            "nothing, and so it is rejected",
            "nothing, so it's quarantined",
            "nothing, so it goes to spam",
            "nothing, they all get quarantined",
            "nothing, it is simply rejected",
            "deliver it and the receiver rejects it",
            "deliver it and then quarantine it",
            "",
        ],
    );
}

/// read-the-headers: both checks passed for hollin-pay.example, which
/// doesn't align with hollin-pharma.example, so DMARC fails and p=reject
/// asks for rejection. Delivering it (both passed) is the trap.
#[test]
fn read_the_headers_answer() {
    trial(
        &module(),
        "07-read-the-headers",
        &[
            "reject",
            "Reject it.",
            "rejected",
            "it's rejected",
            "it is rejected",
            "it should be rejected",
            "it will be rejected",
            "it gets rejected",
            "refused",
            "refuse it",
            "bounce it",
            "bounced",
            "blocked",
            "block it",
            "turned away",
            "turn it away",
            "drop it",
            "p=reject",
            "don't deliver it",
            "do not deliver it",
            "don’t deliver it",
            "not delivered",
            "reject the message",
            "reject it, because hollin-pay.example doesn't align",
            "rejected - neither pass aligns with hollin-pharma.example",
            "rejected since nothing aligns",
            "it fails DMARC and is rejected",
            "reject it (DMARC fails on alignment)",
            "the server rejects it",
            "it fails DMARC so it's rejected",
            "it fails dmarc, so rejected",
            "the message is rejected",
            "The email is rejected.",
        ],
        &[
            "deliver",
            "deliver it",
            "delivered",
            "accept it",
            "it passes",
            "pass",
            "quarantine",
            "quarantine it",
            "spam",
            "junk it",
            "reject or quarantine",
            "rejected or quarantined",
            "the message is rejected, then delivered",
            "rejected, then delivered",
            "not rejected",
            "it isn't rejected",
            "nothing",
            "none",
            "",
        ],
    );
}

/// lock-down-the-tracking-app: six boxes and a stretch, each graded alone.
#[test]
fn lock_down_the_tracking_app_answers() {
    let m = module();
    let dir = "10-lock-down-the-tracking-app";
    // 1: map_embed, the only SameSite=None cookie.
    box_trial(
        &m,
        dir,
        0,
        &[
            "map_embed",
            "MAP_EMBED",
            "the map_embed cookie",
            "map_embed=Zt5",
            "it's map_embed",
            "map_embed, because it's SameSite=None",
            "map_embed (SameSite=None)",
            "map_embed since it's the only None one",
            "only map_embed",
            "map_embed only",
        ],
        &[
            "lang",
            "csrf_t",
            "__Host-track_session",
            "track_session",
            "map_embed and lang",
            "map_embed, lang",
            "map_embed then lang",
            "map_embed, then lang",
            "map",
            "none",
            "all of them",
            "",
        ],
    );
    // 2: lang, the only cookie without Secure.
    box_trial(
        &m,
        dir,
        1,
        &[
            "lang",
            "Lang",
            "the lang cookie",
            "lang=en-AU",
            "it's lang",
            "lang, because it has no Secure",
            "lang (no Secure)",
            "lang: it isn't Secure",
            "only lang",
            "lang only",
            "just lang",
        ],
        &[
            "csrf_t",
            "map_embed",
            "__Host-track_session",
            "lang and csrf_t",
            "lang, csrf_t",
            "lang then csrf_t",
            "lang, then csrf_t",
            "language",
            "none",
            "",
        ],
    );
    // 3: reject, the end of the path from none; quarantine is in Sam's draft.
    box_trial(
        &m,
        dir,
        2,
        &[
            "reject",
            "Reject.",
            "p=reject",
            "p = reject",
            "move to reject",
            "move it to p=reject",
            "to reject",
            "it's reject",
            "the reject policy",
            "reject, once quarantine has run cleanly",
            "reject because reports are clean",
            "reject (the last step)",
        ],
        &[
            "none",
            "p=none",
            "quarantine",
            "p=quarantine",
            "pct=100",
            "quarantine then reject",
            "reject then quarantine",
            "reject and then quarantine",
            "reject, then quarantine",
            "reject; then quarantine",
            "reject or quarantine",
            "quarantine or reject",
            "monitor",
            "",
        ],
    );
    // 4: fail (hard fail) from -all; reject is what a receiver may do.
    box_trial(
        &m,
        dir,
        3,
        &[
            "fail",
            "Fail.",
            "hard fail",
            "hardfail",
            "hard-fail",
            "SPF fail",
            "fails",
            "it fails",
            "it fails SPF",
            "a fail",
            "a hard fail",
            "it gets a fail",
            "failed",
            "fail, because 192.0.2.27 isn't listed and the record ends -all",
            "fail - it isn't in the record",
            "fail (-all)",
            "hard fail since the relay was removed",
            "spf=fail",
            "fail, then DMARC decides",
            "fail and then DMARC decides",
            "fail, and then DMARC decides",
            "fail then the receiver decides",
            "it fails, and DMARC may reject it",
        ],
        &[
            "soft fail",
            "softfail",
            "~all",
            "-all",
            "neutral",
            "pass",
            "reject",
            "rejected",
            "it's rejected",
            "quarantine",
            "fail or softfail",
            "soft fail or fail",
            "fail and softfail",
            "fail and reject",
            "fail then pass",
            "fail and then softfail",
            "fail, then pass",
            "fail, then softfail",
            "none",
            "",
        ],
    );
    // 5: DKIM, signed as larkspur-freight.example, which aligns.
    box_trial(
        &m,
        dir,
        4,
        &[
            "dkim",
            "DKIM",
            "DKIM.",
            "the DKIM signature",
            "DKIM check",
            "DomainKeys Identified Mail",
            "it's DKIM",
            "DKIM, because header.d is larkspur-freight.example",
            "DKIM: it aligns",
            "DKIM aligns",
            "DKIM (aligned with the From: domain)",
            "dkim since the footer broke it",
            "DKIM would have",
            "dkim would have passed",
            "dkim and then dmarc would pass",
            "dkim=pass",
        ],
        &[
            "spf",
            "SPF",
            "the SPF check",
            "dmarc",
            "DMARC",
            "both",
            "spf and dkim",
            "dkim and spf",
            "dkim or spf",
            "dkim, and spf",
            "dkim and dmarc",
            "dkim then spf",
            "dkim, and then spf",
            "dkim, then spf",
            "none",
            "neither",
            "bimi",
            "",
        ],
    );
    // 6: pct=100 (quarantine at full share) or p=reject; a bare DMARC,
    // a DMARC record, p=none, enforcement alone and quarantine fail.
    box_trial(
        &m,
        dir,
        5,
        &[
            "pct=100",
            "PCT=100",
            "pct = 100",
            "pct 100",
            "pct to 100",
            "set pct to 100",
            "raise pct to 100",
            "raise the pct to 100%",
            "100%",
            "100 percent",
            "quarantine at 100%",
            "enforcement at 100%",
            "enforce on all mail",
            "full enforcement",
            "p=reject",
            "reject",
            "move to reject",
            "it's pct=100",
            "pct=100 or p=reject",
            "p=reject or pct=100",
            "quarantine with pct=100",
            "pct=100, since BIMI won't take quarantine at 25%",
            "p=reject (any pct counts)",
            "p=quarantine; pct=100",
            "p=quarantine pct=100",
            "raise pct from 25 to 100",
            "remove the pct tag",
            "remove pct",
            "drop pct=25",
            "quarantine all failing mail",
            "pct=100, p=quarantine",
            "set p=quarantine; pct=100",
            "pct should be 100",
        ],
        &[
            "dmarc",
            "DMARC",
            "a dmarc record",
            "a DMARC policy",
            "dmarc p=none",
            "p=none",
            "enforcement",
            "dmarc enforcement",
            "quarantine",
            "p=quarantine",
            "pct=25",
            "pct=50",
            "pct=100 and p=none",
            "pct=100, p=none",
            "pct should be 25",
            "pct=100 then p=none",
            "pct=100, then p=none",
            "nothing",
            "a mark certificate",
            "a logo",
            "SPF",
            "DKIM",
            "",
        ],
    );
    // Stretch: input validation or parameterised queries; escaping,
    // sanitising, a block list and a firewall in front fail.
    box_trial(
        &m,
        dir,
        6,
        &[
            "input validation",
            "Input validation.",
            "validation",
            "server-side validation",
            "server-side input validation",
            "input validation on the server",
            "allow list",
            "an allow-list",
            "allowlist",
            "allow-list validation",
            "validate the input",
            "validate the reference against a pattern",
            "validating the input with an allow list",
            "input validation with a regex",
            "fullmatch",
            "parameterised queries",
            "parameterized queries",
            "a parameterised query",
            "prepared statements",
            "it's input validation",
            "parameterised queries, so the input stays data",
            "input validation because LK- and six digits is the only valid shape",
            "input validation and parameterised queries",
            "use a parameterised query",
            "allow-list validation on the server",
            "validate it against LK- and six digits",
            "validation with fullmatch",
            "bind variables",
            "validate on the server",
            "Validate on the server.",
        ],
        &[
            "escaping",
            "escape the quotes",
            "sanitise",
            "sanitising the input",
            "sanitize",
            "a block list",
            "blocklist",
            "remove quotes",
            "strip the quotes",
            "WAF",
            "a WAF",
            "a firewall",
            "a web application firewall",
            "client-side validation",
            "validation in the browser",
            "validation (in the browser)",
            "validation, in the browser",
            "encryption",
            "input validation and escaping",
            "use a WAF",
            "validate it against a block list",
            "validation, but only in the browser",
            "",
        ],
    );
}

/// fix-deadlines: N(3). D-201 is due today (on time), D-202 one day
/// overdue, D-204 and D-205 overdue; 4 counts the due-today finding, 2
/// misses the one-day near miss.
#[test]
fn fix_deadlines_answer() {
    trial(
        &module(),
        "07-fix-deadlines",
        &[
            "3",
            "3.",
            "three",
            "Three",
            "3 findings",
            "3 overdue",
            "3 are overdue",
            "about 3",
        ],
        &["2", "4", "1", "5", "6", "0", "3 or 4", "two", "four", ""],
    );
}

/// syslog: N(2). `<34>` is facility 4, severity 2 (34 = 4 x 8 + 2). The
/// number only: 4 (the facility), 34 (the whole PRI) and 5 (the Example's
/// `<13>`) fail, as do a name instead of the number and two numbers.
#[test]
fn syslog_answer() {
    trial(
        &module(),
        "03-syslog",
        &[
            "2",
            "2.",
            "two",
            "Two",
            "2 critical",
            "2 Critical",
            "about 2",
            "exactly 2",
            "2.0",
        ],
        &[
            "4", "34", "5", "6", "3", "0", "1", "7", "4.25", "42", "critical", "2 or 3", "4 and 2",
            "",
        ],
    );
}

/// anomaly-threshold: hour 3, by regex. The 24 hours total 480, so three
/// times the average is 60; hour 03 (63) is the only hour above it. Hour 09,
/// at exactly 60, isn't above (9 fails); the count (63), the threshold (60),
/// the average (20) and the fourth row counted from 1 (4) fail too. The
/// table's column is headed Hour, so "hour 3" and the clock forms pass; the
/// afternoon ("3 pm", "15:00") and hour 13 don't (fix round 1, M1).
#[test]
fn anomaly_threshold_answer() {
    trial(
        &module(),
        "07-anomaly-threshold",
        &[
            "3",
            "03",
            "3.",
            "three",
            "Three",
            "hour 3",
            "Hour 03",
            "03:00",
            "3:00",
            "3am",
            "3 am",
            "3 a.m.",
            "3 AM",
            "03 am",
            "it's 3",
            "about 3",
            "exactly 3",
        ],
        &[
            "3 pm", "15:00", "hour 13", "13", "15", "9", "09", "09:00", "hour 9", "63", "60", "20",
            "4", "2", "10", "3 or 9", "3 and 9", "03:30", "3:30", "nine", "",
        ],
    );
}

/// The chapter 15 re-review's observation, tidied with chapter 16: in
/// alert-tuning's item 2 the right option (72 characters) is now strictly
/// shorter than the longest (76), and not the shortest (67).
#[test]
fn alert_tuning_item_2_lengths() {
    use trainer::check::CheckSpec;
    let m = module();
    let l = sp_choice::lesson(&m, "07-alert-tuning");
    let CheckSpec::Choice { items } = &l.check else {
        panic!("alert-tuning is a choice lesson");
    };
    let lens = |want: bool| -> Vec<usize> {
        items[1]
            .options
            .iter()
            .filter(|o| o.correct == want)
            .map(|o| o.text.chars().count())
            .collect()
    };
    let right = lens(true)[0];
    let wrong = lens(false);
    assert!(right < *wrong.iter().max().unwrap(), "{right} {wrong:?}");
    assert!(right > *wrong.iter().min().unwrap(), "{right} {wrong:?}");
}
