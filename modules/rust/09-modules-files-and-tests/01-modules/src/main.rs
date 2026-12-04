// Adds 10% GST to a price in cents. It stays here, outside the module.
fn with_gst(cents: u32) -> u32 {
    cents + cents / 10
}

// Put Item, label and total in a module named till.

struct Item {
    name: String,
    cents: u32,
}

fn label(item: &Item) -> String {
    format!("{} {}c", item.name, item.cents)
}

fn total(items: &[Item]) -> u32 {
    let mut sum = 0;
    for item in items {
        sum += with_gst(item.cents);
    }
    sum
}

fn main() {
    let basket = vec![
        till::Item { name: String::from("bread"), cents: 450 },
        till::Item { name: String::from("milk"), cents: 320 },
    ];
    println!("{}", till::label(&basket[0]));
    println!("{}", till::label(&basket[1]));
    println!("total with GST: {}c", till::total(&basket));
}
