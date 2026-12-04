use std::fmt;

enum Distance {
    Unknown,
    Metres(u32),
    Kilometres(u32),
}

// Write impl fmt::Display for Distance here.

fn main() {
    let walk = Distance::Metres(350);
    let drive = Distance::Kilometres(12);
    println!("walk: {walk}");
    println!("drive: {}", drive);
    let text = Distance::Unknown.to_string();
    println!("swim: {text}");
}
