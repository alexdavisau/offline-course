enum Level {
    Info,
    Warn,
    Error,
}

// Write tag and needs_action here, above main.

fn main() {
    println!("[{}] {}", tag(Level::Info), needs_action(Level::Info));
    println!("[{}] {}", tag(Level::Warn), needs_action(Level::Warn));
    println!("[{}] {}", tag(Level::Error), needs_action(Level::Error));
}
