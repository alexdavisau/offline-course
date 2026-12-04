// Write total, count_over, dearest and price_list here, above main.

fn main() {
    let prices = [450, 1200, 99];
    println!("{}", total(&prices));
    println!("{}", count_over(&prices, 400));
    println!("{}", dearest(&prices));
    println!("{}", dearest(&[]));
    println!("{}", price_list(&prices));
}
