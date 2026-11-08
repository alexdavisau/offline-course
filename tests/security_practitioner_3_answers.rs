//! Security Practitioner, part 3's choice keys (course plan section 31, item
//! 8; AUTHORING section 13): each choice lesson's right letters, spread
//! evenly over a to d, the right option never the longest, and strictly the
//! shortest in at most a third of each chapter's items. Read from
//! `modules/security-practitioner-3`.

#[path = "support/sp_choice.rs"]
mod sp_choice;

use trainer::module::Module;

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
    ];
    let counts = sp_choice::assert_choice_keys(&m, want);
    // Hardening and containment has sixteen items: four of each.
    assert_eq!(
        counts.into_iter().collect::<Vec<_>>(),
        [
            ("a".to_string(), 4),
            ("b".to_string(), 4),
            ("c".to_string(), 4),
            ("d".to_string(), 4)
        ]
    );
}

#[test]
fn part_3_correct_option_is_never_the_longest() {
    sp_choice::assert_never_longest(&module(), 16);
}

/// The opposite tell: in each chapter the right option is strictly the
/// shortest in at most a third of its choice items (rounded down), so
/// picking the shortest option doesn't pay either.
#[test]
fn part_3_correct_option_is_rarely_the_shortest() {
    sp_choice::assert_rarely_shortest(&module(), 1);
}
