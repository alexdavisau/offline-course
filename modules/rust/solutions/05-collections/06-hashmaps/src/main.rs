// Bring HashMap into scope here.
use std::collections::HashMap;

// Write the functions price_of and order_total here, above main.
fn price_of(prices: &HashMap<String, u32>, item: &str) -> u32 {
    match prices.get(item) {
        Some(cents) => *cents,
        None => 0,
    }
}

fn order_total(prices: &HashMap<String, u32>, items: &[&str]) -> u32 {
    let mut total = 0;
    for item in items {
        total += price_of(prices, item);
    }
    total
}

fn main() {
    let mut menu: HashMap<String, u32> = HashMap::new();
    // Insert the three prices here.
    menu.insert(String::from("flat white"), 550);
    menu.insert(String::from("muffin"), 480);
    menu.insert(String::from("tea"), 400);

    println!("{}", price_of(&menu, "tea"));
    println!("{}", price_of(&menu, "scone"));
    println!("{}", order_total(&menu, &["flat white", "muffin", "scone", "tea"]));
}
