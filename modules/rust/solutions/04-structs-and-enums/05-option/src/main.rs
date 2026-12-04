#[derive(Debug)]
enum Level {
    Info,
    Warn,
    Error,
}

// Write parse_level and level_of here, above main.
fn parse_level(word: &str) -> Option<Level> {
    match word {
        "INFO" => Some(Level::Info),
        "WARN" => Some(Level::Warn),
        "ERROR" => Some(Level::Error),
        _ => None,
    }
}

fn level_of(line: &str) -> Option<Level> {
    match line.split_once(' ') {
        Some((first, _)) => parse_level(first),
        None => None,
    }
}

fn main() {
    println!("{:?}", parse_level("WARN"));
    println!("{:?}", parse_level("warn"));
    println!("{:?}", level_of("ERROR disk full"));
    println!("{:?}", level_of("hello"));
}
