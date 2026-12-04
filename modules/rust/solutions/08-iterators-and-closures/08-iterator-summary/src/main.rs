// Project: rewrite the summary with iterators. The lesson has the brief.
// The code below is carried over from Project: pluggable output. Rewrite
// count_levels, count_sources, table and skipped_lines with iterators and
// closures, and leave the rest as it is.
use std::collections::HashMap;
use std::fmt;

// The sample log. Keep it as it is.
const LOG: &str = "09:15:02 WARN nginx: upstream timed out
09:15:07 INFO cron: nightly backup started
09:16:30 ERROR db: connection refused
09:17:00 DEBUG app: cache warmed
09:18:12 INFO nginx: reload finished

09:20:05 WARN db: slow query: 2.4 s
25:00:00 INFO cron: job started
09:21:40 INFO db: connection restored
10:02:03 ERROR nginx: worker crashed
10:03:17 WARN nginx: disk almost full
10:04:00 INFO
10:05:30 ERROR mail queue stuck
10:26:10 INFO cron: nightly backup done";

// From Parse a log line: a log line's parts.
enum Level {
    Info,
    Warn,
    Error,
}

// The level's name, as the log writes it.
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Level::Info => write!(f, "INFO"),
            Level::Warn => write!(f, "WARN"),
            Level::Error => write!(f, "ERROR"),
        }
    }
}

struct Entry {
    time: String,
    hour: u32,
    level: Level,
    source: String,
    message: String,
}

fn parse_level(word: &str) -> Option<Level> {
    match word {
        "INFO" => Some(Level::Info),
        "WARN" => Some(Level::Warn),
        "ERROR" => Some(Level::Error),
        _ => None,
    }
}

#[derive(Debug)]
enum ParseError {
    TooFewParts,
    BadTime(String),
    UnknownLevel(String),
    NoMessage,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::TooFewParts => write!(f, "too few parts"),
            ParseError::BadTime(time) => write!(f, "bad time {time}"),
            ParseError::UnknownLevel(word) => write!(f, "unknown level {word}"),
            ParseError::NoMessage => write!(f, "no \": \" before the message"),
        }
    }
}

// The number in a two-digit part of a time, when it's below limit.
// parse reads "+9" as 9, so a leading + is refused first.
fn two_digits(text: &str, limit: u32) -> Option<u32> {
    if text.len() != 2 || text.starts_with('+') {
        return None;
    }
    let n: u32 = match text.parse() {
        Ok(n) => n,
        Err(_) => return None,
    };
    if n < limit {
        Some(n)
    } else {
        None
    }
}

// The hour of a time written HH:MM:SS, or None.
fn read_time(text: &str) -> Option<u32> {
    let (hour, rest) = text.split_once(':')?;
    let (minute, second) = rest.split_once(':')?;
    let hour = two_digits(hour, 24)?;
    two_digits(minute, 60)?;
    two_digits(second, 60)?;
    Some(hour)
}

fn parse_time(text: &str) -> Result<u32, ParseError> {
    read_time(text).ok_or(ParseError::BadTime(text.to_string()))
}

fn parse_line(line: &str) -> Result<Entry, ParseError> {
    let (time, rest) = line.split_once(' ').ok_or(ParseError::TooFewParts)?;
    let (word, rest) = rest.split_once(' ').ok_or(ParseError::TooFewParts)?;
    let hour = parse_time(time)?;
    let level = parse_level(word).ok_or(ParseError::UnknownLevel(word.to_string()))?;
    let (source, message) = rest.split_once(": ").ok_or(ParseError::NoMessage)?;
    Ok(Entry {
        time: time.to_string(),
        hour: hour,
        level: level,
        source: source.to_string(),
        message: message.to_string(),
    })
}

fn count_levels(log: &str) -> HashMap<String, u32> {
    log.lines()
        .filter_map(|line| match parse_line(line) {
            Ok(entry) => Some(entry),
            Err(_) => None,
        })
        .fold(HashMap::new(), |mut counts, entry| {
            *counts.entry(entry.level.to_string()).or_insert(0) += 1;
            counts
        })
}

fn count_sources(log: &str) -> HashMap<String, u32> {
    log.lines()
        .filter_map(|line| match parse_line(line) {
            Ok(entry) => Some(entry),
            Err(_) => None,
        })
        .fold(HashMap::new(), |mut counts, entry| {
            *counts.entry(entry.source).or_insert(0) += 1;
            counts
        })
}

// How many good lines there are in each hour, named by its two digits.
fn count_hours(log: &str) -> HashMap<String, u32> {
    log.lines()
        .filter_map(|line| match parse_line(line) {
            Ok(entry) => Some(entry),
            Err(_) => None,
        })
        .fold(HashMap::new(), |mut counts, entry| {
            *counts.entry(entry.time[0..2].to_string()).or_insert(0) += 1;
            counts
        })
}

fn table(counts: &HashMap<String, u32>) -> Vec<String> {
    let mut pairs: Vec<_> = counts.iter().collect();
    pairs.sort();
    pairs
        .iter()
        .map(|(name, count)| format!("{:<8}{:>4}", name, count))
        .collect()
}

// One line for each line that isn't blank and doesn't parse, numbered
// from 1 over every line of the log.
fn skipped_lines(log: &str) -> Vec<String> {
    log.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .filter_map(|(i, line)| match parse_line(line) {
            Ok(_) => None,
            Err(error) => Some(format!("line {}: {}", i + 1, error)),
        })
        .collect()
}

trait Output {
    // A first line before the sections, if the format has one.
    fn header(&self) -> Option<String> {
        None
    }

    // The lines for one section: title is "level" or "source".
    fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String>;

    // The lines after the sections, given the skipped lines.
    fn footer(&self, _skipped: &[String]) -> Vec<String> {
        Vec::new()
    }
}

struct Text;

struct Csv;

impl Output for Text {
    fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(format!("By {title}"));
        for row in table(counts) {
            lines.push(row);
        }
        lines.push(String::from(""));
        lines
    }

    fn footer(&self, skipped: &[String]) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(format!("Skipped lines: {}", skipped.len()));
        for line in skipped {
            lines.push(line.clone());
        }
        lines
    }
}

impl Output for Csv {
    fn header(&self) -> Option<String> {
        Some("section,name,count".to_string())
    }

    fn section(&self, title: &str, counts: &HashMap<String, u32>) -> Vec<String> {
        let mut pairs = Vec::new();
        for (name, count) in counts {
            pairs.push((name.clone(), *count));
        }
        pairs.sort();
        let mut lines = Vec::new();
        for (name, count) in pairs {
            lines.push(format!("{title},{name},{count}"));
        }
        lines
    }
}

fn render<O: Output>(out: &O, log: &str) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(header) = out.header() {
        lines.push(header);
    }
    for line in out.section("level", &count_levels(log)) {
        lines.push(line);
    }
    for line in out.section("source", &count_sources(log)) {
        lines.push(line);
    }
    for line in out.footer(&skipped_lines(log)) {
        lines.push(line);
    }
    lines
}

fn main() {
    let csv = false;
    let lines = if csv { render(&Csv, LOG) } else { render(&Text, LOG) };
    for line in lines {
        println!("{line}");
    }
}
