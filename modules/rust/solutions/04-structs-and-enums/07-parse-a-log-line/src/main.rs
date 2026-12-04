// Project: parse a log line. The lesson has the brief.

// Write Level, Entry, parse_level, parse_line and summary here, above report.
enum Level {
    Info,
    Warn,
    Error,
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

impl Entry {
    fn summary(&self) -> String {
        let mut text = "[".to_string();
        match self.level {
            Level::Info => text.push_str("INFO"),
            Level::Warn => text.push_str("WARN"),
            Level::Error => text.push_str("ERROR"),
        }
        text.push_str("] ");
        text.push_str(&self.source);
        text.push_str(" at ");
        text.push_str(&self.time);
        text.push_str(": ");
        text.push_str(&self.message);
        text
    }
}

// Prints one line's summary, or `skipped: ` and the line.
fn report(line: &str) {
    if let Some(entry) = parse_line(line) {
        println!("{}", entry.summary());
    } else {
        println!("skipped: {line}");
    }
}

fn main() {
    // The sample log. Keep these lines as they are.
    report("09:15:02 WARN nginx: upstream timed out");
    report("09:15:07 INFO cron: nightly backup started");
    report("09:16:30 ERROR db: connection refused");
    report("09:17:00 DEBUG app: cache warmed");
    report("09:18:12 INFO");
    report("09:19:45 WARN disk almost full");
}
