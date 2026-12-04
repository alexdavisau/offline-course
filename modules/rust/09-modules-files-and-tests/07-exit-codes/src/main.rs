// bill: splits a bill, in cents, between some people.
// Usage: bill <cents> <people>

// Turns a command-line argument into a whole number, or None.
fn whole_number(text: &str) -> Option<u32> {
    match text.parse::<u32>() {
        Ok(n) => Some(n),
        Err(_) => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cents = whole_number(&args[1]).unwrap();
    let people = whole_number(&args[2]).unwrap();
    println!("each pays {}, {} left over", cents / people, cents % people);
}
