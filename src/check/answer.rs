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
        MatchMode::Regex => Regex::new(&format!("^(?:{expected})$"))
            .map(|re| re.is_match(a))
            .unwrap_or(false),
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
