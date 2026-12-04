// Project: logtally on the command line. The lesson has the brief.
// This is the code from Rewrite the summary with iterators, all at the top
// level: sort it into mod parse and mod report.

mod parse {
    use std::fmt;

    // From Parse a log line: a log line's parts.
    pub enum Level {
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

    pub struct Entry {
        pub time: String,
        pub hour: u32,
        pub level: Level,
        pub source: String,
        pub message: String,
    }

    pub fn parse_level(word: &str) -> Option<Level> {
        match word {
            "INFO" => Some(Level::Info),
            "WARN" => Some(Level::Warn),
            "ERROR" => Some(Level::Error),
            _ => None,
        }
    }

    #[derive(Debug)]
    pub enum ParseError {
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

    pub fn parse_time(text: &str) -> Result<u32, ParseError> {
        read_time(text).ok_or(ParseError::BadTime(text.to_string()))
    }

    pub fn parse_line(line: &str) -> Result<Entry, ParseError> {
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
}

mod report {
    use super::parse::parse_line;
    use std::collections::HashMap;

    pub fn count_levels(log: &str) -> HashMap<String, u32> {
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

    pub fn count_sources(log: &str) -> HashMap<String, u32> {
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

    pub fn table(counts: &HashMap<String, u32>) -> Vec<String> {
        let mut pairs: Vec<_> = counts.iter().collect();
        pairs.sort();
        pairs
            .iter()
            .map(|(name, count)| format!("{:<8}{:>4}", name, count))
            .collect()
    }

    // One line for each line that isn't blank and doesn't parse, numbered
    // from 1 over every line of the log.
    pub fn skipped_lines(log: &str) -> Vec<String> {
        log.lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
            .filter_map(|(i, line)| match parse_line(line) {
                Ok(_) => None,
                Err(error) => Some(format!("line {}: {}", i + 1, error)),
            })
            .collect()
    }

    pub trait Output {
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

    pub struct Text;

    pub struct Csv;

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

    pub fn render<O: Output>(out: &O, log: &str) -> Vec<String> {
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
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("usage: logtally <file> [--csv]");
        std::process::exit(2);
    }
    let csv = args.len() == 3;
    if csv && args[2] != "--csv" {
        eprintln!("usage: logtally <file> [--csv]");
        std::process::exit(2);
    }
    let path = &args[1];
    let log = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("logtally: can't read {path}: {error}");
            std::process::exit(1);
        }
    };
    let lines = if csv {
        report::render(&report::Csv, &log)
    } else {
        report::render(&report::Text, &log)
    };
    for line in lines {
        println!("{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::parse::*;

    #[test]
    fn good_line() {
        let entry = parse_line("09:15:02 WARN nginx: upstream timed out").unwrap();
        assert!(matches!(entry.level, Level::Warn));
        assert_eq!(entry.source, "nginx");
        assert_eq!(entry.message, "upstream timed out");
        assert_eq!(entry.hour, 9);
    }

    #[test]
    fn unknown_level() {
        let result = parse_line("09:17:00 DEBUG app: cache warmed");
        assert!(matches!(result, Err(ParseError::UnknownLevel(_))));
    }

    #[test]
    fn too_few_parts() {
        assert!(matches!(parse_line("09:15:02"), Err(ParseError::TooFewParts)));
    }
}
