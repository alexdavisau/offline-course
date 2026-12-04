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
    if args.len() != 3 {
        eprintln!("usage: bill <cents> <people>");
        std::process::exit(2);
    }
    let cents = match whole_number(&args[1]) {
        Some(n) => n,
        None => {
            eprintln!("bill: not a whole number: {}", args[1]);
            std::process::exit(1);
        }
    };
    let people = match whole_number(&args[2]) {
        Some(n) => n,
        None => {
            eprintln!("bill: not a whole number: {}", args[2]);
            std::process::exit(1);
        }
    };
    if people == 0 {
        eprintln!("bill: can't split a bill between 0 people");
        std::process::exit(1);
    }
    println!("each pays {}, {} left over", cents / people, cents % people);
}
