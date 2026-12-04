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

fn parse_line(line: &str) -> Option<Entry> {
    if let Some((time, rest)) = line.split_once(' ') {
        if let Some((word, rest)) = rest.split_once(' ') {
            if let Some(level) = parse_level(word) {
                if let Some((source, message)) = rest.split_once(": ") {
                    return Some(Entry {
                        time: time.to_string(),
                        level: level,
                        source: source.to_string(),
                        message: message.to_string(),
                    });
                }
            }
        }
    }
    None
}

// Write ParseError, describe, parse_time and skipped_lines where you
// like, above report.

fn count_levels(log: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for line in log.lines() {
        if let Some(entry) = parse_line(line) {
            *counts.entry(entry.level.name().to_string()).or_insert(0) += 1;
        }
    }
    counts
}

fn count_sources(log: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for line in log.lines() {
        if let Some(entry) = parse_line(line) {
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
}

fn main() {
    report(LOG);
}
