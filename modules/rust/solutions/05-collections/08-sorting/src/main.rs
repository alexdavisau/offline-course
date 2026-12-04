use std::collections::HashMap;

// Write the function sorted_pairs here, above main.
fn sorted_pairs(counts: &HashMap<String, u32>) -> Vec<(String, u32)> {
    let mut pairs = Vec::new();
    for (name, count) in counts {
        pairs.push((name.clone(), *count));
    }
    pairs.sort();
    pairs
}

fn main() {
    let mut basket: HashMap<String, u32> = HashMap::new();
    basket.insert(String::from("pear"), 4);
    basket.insert(String::from("fig"), 9);
    basket.insert(String::from("Apple"), 2);
    basket.insert(String::from("banana"), 1);
    for (fruit, count) in sorted_pairs(&basket) {
        println!("{fruit}: {count}");
    }
}
