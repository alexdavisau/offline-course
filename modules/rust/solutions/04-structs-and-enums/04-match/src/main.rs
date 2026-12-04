enum Level {
    Info,
    Warn,
    Error,
}

// Write tag and needs_action here, above main.
fn tag(level: Level) -> String {
    match level {
        Level::Info => "INFO".to_string(),
        Level::Warn => "WARN".to_string(),
        Level::Error => "ERROR".to_string(),
    }
}

fn needs_action(level: Level) -> bool {
    match level {
        Level::Info => false,
        _ => true,
    }
}

fn main() {
    println!("[{}] {}", tag(Level::Info), needs_action(Level::Info));
    println!("[{}] {}", tag(Level::Warn), needs_action(Level::Warn));
    println!("[{}] {}", tag(Level::Error), needs_action(Level::Error));
}
