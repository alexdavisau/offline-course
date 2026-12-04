struct Trip {
    from: String,
    to: String,
    km: u32,
}

// Write impl Trip here: new, route and is_long.
impl Trip {
    fn new(from: &str, to: &str, km: u32) -> Self {
        Self { from: from.to_string(), to: to.to_string(), km: km }
    }

    fn route(&self) -> String {
        let mut text = self.from.clone();
        text.push_str(" to ");
        text.push_str(&self.to);
        text
    }

    fn is_long(&self) -> bool {
        self.km >= 300
    }
}

fn main() {
    let trip = Trip::new("Sydney", "Newcastle", 160);
    println!("{}", trip.route());
    println!("long: {}", trip.is_long());
    let drive = Trip::new("Perth", "Albany", 418);
    println!("{}", drive.route());
    println!("long: {}", drive.is_long());
}
