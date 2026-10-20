use std::fs;
use std::path::Path;
use trainer::check::{run_check, CheckContext, CheckSpec};

fn ctx<'a>(dir: &'a Path, answer: Option<&'a str>) -> CheckContext<'a> {
    CheckContext {
        module_dir: dir,
        lesson_dir: dir,
        work_dir: dir,
        answer,
        answers: None,
        nvim_lesson: false,
        exec: trainer::check::exec::default_exec(),
    }
}

fn answer_spec(expected: &str, mode: &str, hint: Option<&str>) -> CheckSpec {
    let mut s = format!("type = \"answer\"\nexpected = {expected:?}\nmatch = \"{mode}\"\n");
    if let Some(h) = hint {
        s.push_str(&format!("hint = {h:?}\n"));
    }
    toml::from_str(&s).unwrap()
}

fn file_equals(file: &str, expected: &str) -> CheckSpec {
    CheckSpec::FileEquals {
        file: file.into(),
        expected: expected.into(),
    }
}

#[test]
fn answer_exact() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("Hello", "exact", None);
    assert!(run_check(&spec, &ctx(d.path(), Some("  Hello \n"))).passed);
    assert!(!run_check(&spec, &ctx(d.path(), Some("hello"))).passed);
}

#[test]
fn answer_case_insensitive() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("Hello", "case_insensitive", None);
    assert!(run_check(&spec, &ctx(d.path(), Some("hELLO"))).passed);
    assert!(!run_check(&spec, &ctx(d.path(), Some("help"))).passed);
}

#[test]
fn answer_regex_full_match_only() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("^a", "regex", None);
    assert!(run_check(&spec, &ctx(d.path(), Some("a"))).passed);
    assert!(!run_check(&spec, &ctx(d.path(), Some("ab"))).passed);
    let alt = answer_spec("a|b", "regex", None);
    assert!(!run_check(&alt, &ctx(d.path(), Some("ab"))).passed);
}

#[test]
fn answer_number_tolerance() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("5", "number", None);
    assert!(run_check(&spec, &ctx(d.path(), Some("5.0"))).passed);
    assert!(!run_check(&spec, &ctx(d.path(), Some("5.1"))).passed);
    assert!(!run_check(&spec, &ctx(d.path(), Some("six"))).passed);
}

/// Ruling (Case 0 review): number answers accept English number words up to
/// one thousand and up to three trailing words of letters ("5 customers").
#[test]
fn answer_number_words_and_units() {
    let d = tempfile::tempdir().unwrap();
    let pass = |exp: &str, a: &str| {
        run_check(&answer_spec(exp, "number", None), &ctx(d.path(), Some(a))).passed
    };
    for (exp, a) in [
        ("5", "five"),
        ("5", "Five"),
        ("5", "5 customers"),
        ("5", "five objects"),
        ("0", "zero"),
        ("13", "thirteen"),
        ("45", "forty-five"),
        ("45", "forty five"),
        ("45", "Forty-Five customers"),
        ("40", "40 active customers"),
        ("40", "forty active customers"),
        ("40", "40 active customers today"),
        ("100", "one hundred"),
        ("105", "one hundred and five"),
        ("999", "nine hundred and ninety-nine"),
        ("1000", "one thousand"),
        ("2.5", "2.5 hours"),
        ("-3", "-3 degrees"),
        ("16", "16 give-ups"),
        ("16", "sixteen give-ups"),
        ("36", "thirty-six check-ins"),
        ("12", "12 give-ups in total"),
    ] {
        assert!(pass(exp, a), "{a:?} should match {exp}");
    }
    for (exp, a) in [
        ("5", "5 or 6"),
        ("5", "five or six"),
        ("5", "5 or six"),
        ("5", "five five"),
        ("5", "5 customers in total now"),
        ("5", "5 customers2"),
        ("5", "customers 5"),
        ("45", "forty-fivee"),
        ("45", "fourty-five"),
        ("1000", "1,0000"),
        ("2000", "two thousand"),
        ("5", "and"),
        ("50", "fifty-"),
        ("5", "six"),
        ("16", "16 or seventeen"),
        ("16", "16 to seventeen"),
        ("12", "12 or thirteen"),
        ("16", "16 give-ups-"),
        ("16", "16 -ups"),
        ("16", "16 forty-five"),
        ("16", "16 give-ups in a row"),
    ] {
        assert!(!pass(exp, a), "{a:?} should not match {exp}");
    }
}

/// Final-wave number-mode limits (M6): a leading hedge word, a trailing "of
/// the <total>" clause, a unit glued to the digits, and `$` / `%`. Number
/// words hidden in hyphenated trailing words stay out (M7).
#[test]
fn answer_number_hedges_totals_units_and_symbols() {
    let d = tempfile::tempdir().unwrap();
    let pass = |exp: &str, a: &str| {
        run_check(&answer_spec(exp, "number", None), &ctx(d.path(), Some(a))).passed
    };
    for (exp, a) in [
        // (a) one leading hedge word
        ("752", "about 752"),
        ("752", "around 752 late deliveries"),
        ("752", "Roughly 752"),
        ("752", "approximately 752"),
        ("752", "exactly 752"),
        ("16", "only sixteen"),
        ("16", "just 16 give-ups"),
        // (b) a trailing "of [the] <number> [words]" clause
        ("752", "752 of the 3075 deliveries"),
        ("752", "752 of 3075"),
        ("752", "about 752 of the 3075"),
        ("5", "five of the 20 customers"),
        ("5", "5 of them"),
        // (c) a letter unit glued to the digits
        ("36", "36h"),
        ("44", "44hrs"),
        ("3", "3days"),
        ("2.5", "2.5h"),
        ("3", "about 3days"),
        // (d) one leading $ and one trailing %
        ("5", "$5"),
        ("4.5", "$4.50"),
        ("75.5", "75.5%"),
        ("75.5", "75.5% on time"),
        ("5", "about $5"),
        // hyphenated letter words still pass
        ("16", "16 give-ups"),
        ("36", "36 check-ins"),
        // (f) spaced symbols and thousands commas
        ("75", "75 %"),
        ("75", "75 % on time"),
        ("20", "$ 20"),
        ("4.5", "$ 4.50"),
        ("1000", "1,000"),
        ("1000.5", "$1,000.50"),
        ("1000", "1,000 customers"),
        ("1234567", "1,234,567"),
        ("-1000", "-1,000"),
        ("5", "about $ 5"),
    ] {
        assert!(pass(exp, a), "{a:?} should match {exp}");
    }
    for (exp, a) in [
        // (a) not almost/nearly (they change the value), and only one hedge
        ("752", "almost 752"),
        ("752", "nearly 752"),
        ("752", "about about 752"),
        ("752", "about"),
        // (b) the clause needs a number, and the first number is the value
        ("3075", "752 of the 3075 deliveries"),
        ("752", "752 of the many deliveries we had today"),
        // (c) the glued suffix is letters only and not a number word
        ("3", "3five"),
        ("3", "3h2"),
        ("3", "3-days"),
        // (d) one of each, in their places
        ("5", "$$5"),
        ("5", "5$"),
        ("75", "%75"),
        ("75", "75%%"),
        // M7: number words and joiners inside hyphenated trailing words
        ("752", "752 and-a-half"),
        ("752", "752 or-seven-hundred"),
        ("752", "752 give-or-take-ten"),
        ("752", "752 or so"),
        ("752", "752 half"),
        // (e) fractions in words aren't supported: ask in a fixed unit
        ("15", "a quarter of an hour"),
        // (f) a comma that isn't a thousands separator, and stray symbols
        ("100", "1,00"),
        ("1", "1,00"),
        ("10.5", "10,5"),
        ("105", "10,5"),
        ("10000", "1,0000"),
        ("1000", ",1000"),
        ("0", "$ %"),
        ("75", "% 75"),
        ("75", "75 % %"),
        // still rejected
        ("5", "5 or 6"),
        ("5", "five or six"),
    ] {
        assert!(!pass(exp, a), "{a:?} should not match {exp}");
    }
}

#[test]
fn answer_failure_copy_with_and_without_hint() {
    let d = tempfile::tempdir().unwrap();
    let with = answer_spec("a", "exact", Some("try again"));
    let out = run_check(&with, &ctx(d.path(), Some("b")));
    assert_eq!(
        out.failures,
        vec![r#"you answered "b", which isn't right — try again"#]
    );
    let without = answer_spec("a", "exact", None);
    let out = run_check(&without, &ctx(d.path(), Some("b")));
    assert_eq!(out.failures, vec![r#"you answered "b", which isn't right"#]);
}

#[test]
fn empty_answer_message() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("a", "exact", None);
    for a in [Some("   "), None] {
        let out = run_check(&spec, &ctx(d.path(), a));
        assert!(!out.passed);
        assert_eq!(out.failures, vec!["type an answer first"]);
    }
}

#[test]
fn file_equals_normalises() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.txt"), "one  \r\ntwo\t\r\nthree\n\n\n").unwrap();
    assert!(
        run_check(
            &file_equals("a.txt", "one\ntwo\nthree"),
            &ctx(d.path(), None)
        )
        .passed
    );
    fs::write(d.path().join("b.txt"), "one\ntwo").unwrap();
    assert!(run_check(&file_equals("b.txt", "one\ntwo\n"), &ctx(d.path(), None)).passed);
}

#[test]
fn file_equals_reports_first_diff_line() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.txt"), "one\ntwx\nthree\n").unwrap();
    let out = run_check(
        &file_equals("a.txt", "one\ntwo\nthree"),
        &ctx(d.path(), None),
    );
    assert!(!out.passed);
    assert_eq!(
        out.failures,
        vec![r#"a.txt line 2 should be "two" but is "twx""#]
    );

    fs::write(d.path().join("b.txt"), "one\n").unwrap();
    let out = run_check(&file_equals("b.txt", "one\ntwo"), &ctx(d.path(), None));
    assert_eq!(out.failures, vec!["b.txt has 1 lines, expected 2"]);
}

#[test]
fn file_contains_lists_each_missing_needle() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.txt"), "alpha beta").unwrap();
    let spec = CheckSpec::FileContains {
        file: "a.txt".into(),
        needles: vec!["alpha".into(), "gamma".into(), "delta".into()],
    };
    let out = run_check(&spec, &ctx(d.path(), None));
    assert!(!out.passed);
    assert_eq!(
        out.failures,
        vec!["a.txt is missing: gamma", "a.txt is missing: delta"]
    );
}

#[test]
fn missing_file_message() {
    let d = tempfile::tempdir().unwrap();
    let out = run_check(&file_equals("nope.txt", "x"), &ctx(d.path(), None));
    assert_eq!(out.failures, vec!["nope.txt doesn't exist yet"]);
}

#[test]
fn non_utf8_is_readable_failure() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.bin"), [0xff, 0xfe, 0x00]).unwrap();
    let out = run_check(&file_equals("a.bin", "x"), &ctx(d.path(), None));
    assert_eq!(
        out.failures,
        vec!["a.bin isn't readable text (is it saved as UTF-8?)"]
    );
}

#[test]
fn file_check_rejects_escape() {
    let d = tempfile::tempdir().unwrap();
    let work = d.path().join("work");
    fs::create_dir(&work).unwrap();
    fs::write(d.path().join("x"), "secret").unwrap();
    let out = run_check(&file_equals("../x", "secret"), &ctx(&work, None));
    assert!(!out.passed);
    assert!(!out.failures.is_empty());
    let abs = d.path().join("x");
    let out = run_check(
        &file_equals(abs.to_str().unwrap(), "secret"),
        &ctx(&work, None),
    );
    assert!(!out.passed);
}

#[test]
fn spec_parses_from_toml() {
    let a: CheckSpec = toml::from_str("type='answer'\nexpected='x'").unwrap();
    assert!(matches!(a, CheckSpec::Answer { .. }));
    let f: CheckSpec = toml::from_str("type='file_equals'\nfile='f'\nexpected='x'").unwrap();
    assert!(matches!(f, CheckSpec::FileEquals { .. }));
    let c: CheckSpec = toml::from_str("type='file_contains'\nfile='f'\nneedles=['x']").unwrap();
    assert!(matches!(c, CheckSpec::FileContains { .. }));
    let s: CheckSpec =
        toml::from_str("type='sql_rows'\nseed='s.sql'\nquery='select 1'\nexpected=[[1]]").unwrap();
    assert!(matches!(s, CheckSpec::SqlRows { ordered: false, .. }));
    let cmd: CheckSpec = toml::from_str("type='command'\nrun=['ls']").unwrap();
    assert!(matches!(
        cmd,
        CheckSpec::Command {
            timeout_secs: 5,
            ..
        }
    ));
    let cr: CheckSpec = toml::from_str(
        "type='criteria'\n[[items]]\nname='n'\n[items.check]\ntype='answer'\nexpected='x'",
    )
    .unwrap();
    assert!(matches!(cr, CheckSpec::Criteria { .. }));
}

#[test]
fn answer_invalid_regex_reports_lesson_fault() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("(", "regex", None);
    let out = run_check(&spec, &ctx(d.path(), Some("x")));
    assert!(!out.passed);
    assert_eq!(out.failures.len(), 1);
    assert!(
        out.failures[0].starts_with("this lesson's check has an invalid pattern: "),
        "{:?}",
        out.failures
    );
}

#[test]
fn answer_invalid_regex_keeps_the_cause() {
    let d = tempfile::tempdir().unwrap();
    let out = run_check(&answer_spec("(", "regex", None), &ctx(d.path(), Some("x")));
    let msg = &out.failures[0];
    assert!(msg.contains("unclosed group"), "{msg}");
    assert!(!msg.ends_with("regex parse error:"), "{msg}");
}

/// Final review: trailing `.`, `!`, `?` and one pair of wrapping quotes are
/// ignored in every mode except `exact` and `regex`.
#[test]
fn answer_case_insensitive_ignores_trailing_punctuation_and_quotes() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("Hello", "case_insensitive", None);
    for a in [
        "Hello.",
        "hello!",
        "HELLO?!",
        "'hello'",
        "\"Hello.\"",
        "\"hello\".",
        "“hello”",
    ] {
        assert!(run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    for a in ["help.", "hello, world.", "''hello''"] {
        assert!(!run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    // An expected value with punctuation is normalised the same way.
    let bang = answer_spec("Hi!", "case_insensitive", None);
    assert!(run_check(&bang, &ctx(d.path(), Some("hi"))).passed);
}

#[test]
fn answer_number_ignores_trailing_punctuation_and_quotes() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("5", "number", None);
    for a in ["5.", "5!", "5?", "5 customers.", "\"5\"", "'five'.", "5.0."] {
        assert!(run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    for a in ["6.", "5 or 6.", "5,"] {
        assert!(!run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
}

#[test]
fn answer_regex_accepts_trailing_sentence_punctuation() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("a|b", "regex", None);
    for a in ["a", "a.", "b!", "a?!", "b..."] {
        assert!(run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    // Still a full match.
    for a in ["ab", "a.b", ".a"] {
        assert!(!run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
}

/// neovim-config round 1 (M2): one pair of wrapping quotes is ignored in
/// regex mode too, as in `case_insensitive` and `number`, so `"no"` passes
/// a pattern written for `no`. A pattern that already accepts the quotes
/// still does.
#[test]
fn answer_regex_ignores_one_pair_of_wrapping_quotes() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("(?i)no", "regex", None);
    for a in [
        "\"no\"", "'No'", "`no`", "“no”", "‘no’", "\"no.\"", "\"no\".",
    ] {
        assert!(run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    // One pair only, and only a pair that wraps the whole answer.
    for a in ["''no''", "\"no", "no\"", "\"yes\"", "\"no\" or \"yes\""] {
        assert!(!run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
    let quoted = answer_spec("[\"']?73[\"']?", "regex", None);
    for a in ["73", "\"73\"", "'73'"] {
        assert!(run_check(&quoted, &ctx(d.path(), Some(a))).passed, "{a}");
    }
}

#[test]
fn answer_exact_keeps_punctuation() {
    let d = tempfile::tempdir().unwrap();
    let spec = answer_spec("Hello", "exact", None);
    for a in ["Hello.", "'Hello'", "Hello!"] {
        assert!(!run_check(&spec, &ctx(d.path(), Some(a))).passed, "{a}");
    }
}

/// The bundled lessons the final review named, with sentence-style answers.
#[test]
fn bundled_answers_accept_sentence_punctuation() {
    let cases = [
        ("modules/vim", "modes", "Two modes."),
        ("modules/vim", "modes", "2."),
        ("modules/vim", "undo-redo", "green blue."),
        ("modules/vim", "undo-redo", "Green Blue!"),
        ("modules/python", "what-is-a-comparison", "True."),
        ("modules/python", "what-is-a-comparison", "\"True\""),
        ("modules/python", "combining-conditions", "False."),
        ("modules/python", "what-is-a-type", "'73'."),
        ("modules/case-0", "reading-lineage", "5 objects."),
        ("modules/case-0", "fresh-but-frozen-no-sql", "5 customers."),
        ("modules/case-0", "who-was-told-no-sql", "None of them."),
        ("modules/case-0", "who-was-told-no-sql", "nobody?"),
        ("modules/case-0", "empty-inbox-no-sql", "14 May 2026."),
    ];
    for (dir, key, answer) in cases {
        let m = trainer::module::load_module(Path::new(dir)).unwrap();
        let l = m
            .lesson(key)
            .unwrap_or_else(|| panic!("{dir} has no {key}"));
        let d = tempfile::tempdir().unwrap();
        let o = run_check(&l.check, &ctx(d.path(), Some(answer)));
        assert!(o.passed, "{key} {answer:?}: {:?}", o.failures);
    }
}

/// Typical wrong answers still fail once punctuation is ignored.
#[test]
fn bundled_answers_still_reject_wrong_sentences() {
    let cases = [
        ("modules/vim", "modes", "Three modes."),
        ("modules/vim", "undo-redo", "blue green."),
        ("modules/python", "what-is-a-comparison", "False."),
        ("modules/python", "combining-conditions", "\"True\"!"),
        ("modules/case-0", "fresh-but-frozen-no-sql", "5 or 6."),
        ("modules/case-0", "who-was-told-no-sql", "Two of them."),
        ("modules/case-0", "empty-inbox-no-sql", "15 May 2026."),
    ];
    for (dir, key, answer) in cases {
        let m = trainer::module::load_module(Path::new(dir)).unwrap();
        let l = m.lesson(key).unwrap();
        let d = tempfile::tempdir().unwrap();
        let o = run_check(&l.check, &ctx(d.path(), Some(answer)));
        assert!(!o.passed, "{key} {answer:?} passed");
    }
}
