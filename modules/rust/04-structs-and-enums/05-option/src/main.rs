#[derive(Debug)]
enum Level {
    Info,
    Warn,
    Error,
}

// Write parse_level and level_of here, above main.

fn main() {
    println!("{:?}", parse_level("WARN"));
    println!("{:?}", parse_level("warn"));
    println!("{:?}", level_of("ERROR disk full"));
    println!("{:?}", level_of("hello"));
}
