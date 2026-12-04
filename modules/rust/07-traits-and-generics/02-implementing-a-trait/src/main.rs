trait Shipping {
    fn describe(&self) -> String;

    fn fee(&self) -> u32 {
        10
    }

    fn line(&self) -> String {
        format!("{}: ${}", self.describe(), self.fee())
    }
}

struct Parcel {
    kg: u32,
}

struct Letter {
    to: String,
}

// Write impl Shipping for Parcel and impl Shipping for Letter here.

fn main() {
    let books = Parcel { kg: 3 };
    let card = Letter { to: String::from("Jo") };
    println!("{}", books.line());
    println!("{}", card.line());
}
