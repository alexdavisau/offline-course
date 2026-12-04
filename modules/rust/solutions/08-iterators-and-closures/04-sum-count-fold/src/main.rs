// Write total, count_over, dearest and price_list here, above main.
fn total(prices: &[u32]) -> u32 {
    prices.iter().sum()
}

fn count_over(prices: &[u32], limit: u32) -> usize {
    prices.iter().filter(|p| **p > limit).count()
}

fn dearest(prices: &[u32]) -> u32 {
    match prices.iter().max() {
        Some(p) => *p,
        None => 0,
    }
}

fn price_list(prices: &[u32]) -> String {
    prices.iter().fold(String::new(), |mut acc, p| {
        if !acc.is_empty() {
            acc.push_str(" + ");
        }
        acc.push_str(&p.to_string());
        acc
    })
}

fn main() {
    let prices = [450, 1200, 99];
    println!("{}", total(&prices));
    println!("{}", count_over(&prices, 400));
    println!("{}", dearest(&prices));
    println!("{}", dearest(&[]));
    println!("{}", price_list(&prices));
}
