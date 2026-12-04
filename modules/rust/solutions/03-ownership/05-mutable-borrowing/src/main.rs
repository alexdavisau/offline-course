// Write the function add_stars here, above main.
fn add_stars(text: &mut String, stars: u32) {
    for n in 1..=stars {
        text.push_str("*");
    }
}

fn main() {
    let mut review = String::from("Pizza: ");
    add_stars(&mut review, 4);
    println!("{review}");
}
