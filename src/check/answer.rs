use super::{CheckOutcome, MatchMode};
use regex::Regex;

pub fn check_answer(
    expected: &str,
    mode: MatchMode,
    hint: Option<&str>,
    answer: Option<&str>,
) -> CheckOutcome {
    let a = answer.unwrap_or("").trim();
    if a.is_empty() {
        return CheckOutcome::from_failures(vec!["type an answer first".to_string()]);
    }
    let ok = match mode {
        MatchMode::Exact => a == expected,
        MatchMode::CaseInsensitive => a.to_lowercase() == expected.to_lowercase(),
        MatchMode::Regex => match Regex::new(&format!("^(?:{expected})$")) {
            Ok(re) => re.is_match(a),
            Err(e) => {
                // The first line is only "regex parse error:"; the cause is last.
                let text = e.to_string();
                let cause = text.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("");
                return CheckOutcome::from_failures(vec![format!(
                    "this lesson's check has an invalid pattern: {}",
                    cause.trim()
                )]);
            }
        },
        MatchMode::Number => match (a.parse::<f64>(), expected.trim().parse::<f64>()) {
            (Ok(x), Ok(y)) => (x - y).abs() <= 1e-9,
            _ => false,
        },
    };
    if ok {
        return CheckOutcome::from_failures(vec![]);
    }
    let mut msg = format!("you answered \"{a}\", which isn't right");
    if let Some(h) = hint {
        msg.push_str(" — ");
        msg.push_str(h);
    }
    CheckOutcome::from_failures(vec![msg])
}
