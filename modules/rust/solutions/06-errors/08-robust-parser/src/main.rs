// Project: robust parser. The lesson has the brief.
// Carried over from Count entries by level: parsing a line, counting by
// level and by source, the tables and the report.
use std::collections::HashMap;

// The sample log. Keep it as it is.
const LOG: &str = "09:15:02 WARN nginx: upstream timed out
09:15:07 INFO cron: nightly backup started
09:16:30 ERROR db: connection refused
09:17:00 DEBUG app: cache warmed
09:17:45 INFO nginx: reloaded config
09:18:12 INFO db: connection restored
09:19:45 WARN db: slow query
09:20:00 WARN disk almost full
09:21:03 INFO nginx: health check ok

09:22:10 WARN nginx: upstream timed out
09:30:00 ERROR cron: job failed
09:31:15 INFO
";

// From Parse a log line: a log line's parts.
enum Level {
    Info,
    Warn,
    Error,
}

impl Level {
    // The level's name, as the log writes it.
    fn name(&self) -> &str {
        match self {
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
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

impl ParseError {
    fn describe(&self) -> String {
        match self {
            ParseError::TooFewParts => String::from("too few parts"),
            ParseError::BadTime(time) => format!("bad time {time}"),
            ParseError::UnknownLevel(word) => format!("unknown level {word}"),
            ParseError::NoMessage => String::from("no \": \" before the message"),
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
    let mut counts = HashMap::new();
    for line in log.lines() {
        if let Ok(entry) = parse_line(line) {
            *counts.entry(entry.level.name().to_string()).or_insert(0) += 1;
        }
    }
    counts
}

fn count_sources(log: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for line in log.lines() {
        if let Ok(entry) = parse_line(line) {
            *counts.entry(entry.source).or_insert(0) += 1;
        }
    }
    counts
}

fn table(counts: &HashMap<String, u32>) -> Vec<String> {
    let mut pairs = Vec::new();
    for (name, count) in counts {
        pairs.push((name.clone(), *count));
    }
    pairs.sort();
    let mut rows = Vec::new();
    for (name, count) in pairs {
        rows.push(format!("{:<8}{:>4}", name, count));
    }
    rows
}

// One line for each line that isn't blank and doesn't parse, numbered
// from 1 over every line of the log.
fn skipped_lines(log: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut number = 0;
    for line in log.lines() {
        number += 1;
        if let Err(e) = parse_line(line) {
            if !line.trim().is_empty() {
                found.push(format!("line {number}: {}", e.describe()));
            }
        }
    }
    found
}

// Prints the report for log.
fn report(log: &str) {
    println!("By level");
    for row in table(&count_levels(log)) {
        println!("{row}");
    }
    println!("");
    println!("By source");
    for row in table(&count_sources(log)) {
        println!("{row}");
    }
    let lines = skipped_lines(log);
    println!("");
    println!("Skipped lines: {}", lines.len());
    for line in &lines {
        println!("{line}");
    }
}

fn main() {
    report(LOG);
}
