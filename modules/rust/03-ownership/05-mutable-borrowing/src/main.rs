// Write the function add_stars here, above main.

fn main() {
    let review = String::from("Pizza: ");
    add_stars(&mut review, 4);
    println!("{review}");
}
