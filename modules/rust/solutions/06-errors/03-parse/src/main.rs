fn main() {
    // One field from a booking form, as it was typed.
    let field = " 12 ";
    let price = 5;
    // Print what the tickets cost, or why the field isn't a number.
    match field.trim().parse::<u32>() {
        Ok(tickets) => println!("{tickets} tickets cost {} dollars", tickets * price),
        Err(e) => println!("not a number: {e}"),
    }
}
