// Write the function multiples here, above main.
fn multiples(step: u32, limit: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut k = step;
    while k <= limit {
        found.push(k);
        k = k + step;
    }
    found
}

fn main() {
    let fours = multiples(4, 20);
    println!("{:?}", fours);
    println!("{} of them, the second is {}", fours.len(), fours[1]);
}
