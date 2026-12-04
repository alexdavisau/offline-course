struct Trip {
    from: String,
    to: String,
    km: u32,
}

// Write impl Trip here: new, route and is_long.

fn main() {
    let trip = Trip::new("Sydney", "Newcastle", 160);
    println!("{}", trip.route());
    println!("long: {}", trip.is_long());
    let drive = Trip::new("Perth", "Albany", 418);
    println!("{}", drive.route());
    println!("long: {}", drive.is_long());
}
