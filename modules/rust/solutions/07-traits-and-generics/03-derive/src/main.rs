use std::collections::HashMap;

// Add one #[derive(…)] line above the enum, so that main compiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Size {
    Small,
    Medium,
    Large,
}

fn main() {
    let mut orders = vec![Size::Large, Size::Small, Size::Large, Size::Medium];
    let first = orders[0];
    orders.sort();
    println!("{:?}", orders);
    println!("first was {:?}", first);
    println!("{}", first == Size::Large);
    println!("{}", Size::Small < Size::Medium);
    let mut counts = HashMap::new();
    for size in &orders {
        *counts.entry(*size).or_insert(0) += 1;
    }
    println!("{:?}", counts.get(&Size::Large));
}
