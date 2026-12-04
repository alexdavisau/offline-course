// Write the function parking_fee here, above main.
fn parking_fee(hours: u32) -> u32 {
    if hours <= 1 {
        return 0;
    }
    let fee = (hours - 1) * 4;
    if fee > 20 {
        20
    } else {
        fee
    }
}

fn main() {
    println!("2 hours: ${}", parking_fee(2));
    println!("9 hours: ${}", parking_fee(9));
}
