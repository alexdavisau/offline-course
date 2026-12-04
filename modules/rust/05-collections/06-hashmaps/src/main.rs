// Bring HashMap into scope here.

// Write the functions price_of and order_total here, above main.

fn main() {
    let mut menu: HashMap<String, u32> = HashMap::new();
    // Insert the three prices here.

    println!("{}", price_of(&menu, "tea"));
    println!("{}", price_of(&menu, "scone"));
    println!("{}", order_total(&menu, &["flat white", "muffin", "scone", "tea"]));
}
