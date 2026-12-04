use std::fmt;

trait Weight {
    fn grams(&self) -> u32;
}

struct Apple {
    grams: u32,
}

struct Bag {
    apples: u32,
}

impl Weight for Apple {
    fn grams(&self) -> u32 {
        self.grams
    }
}

impl Weight for Bag {
    fn grams(&self) -> u32 {
        self.apples * 150
    }
}

impl fmt::Display for Apple {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "apple")
    }
}

impl fmt::Display for Bag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "bag of {} apples", self.apples)
    }
}

// Write total, label and is_heavy here.

fn main() {
    let lunch = [Apple { grams: 180 }, Apple { grams: 150 }];
    let shop = [Bag { apples: 4 }, Bag { apples: 6 }];
    println!("{}", total(&lunch));
    println!("{}", total(&shop));
    println!("{}", label(&lunch[0]));
    println!("{}", label(&shop[1]));
    println!("{}", is_heavy(&shop[1]));
    println!("{}", is_heavy(&Bag { apples: 7 }));
}
