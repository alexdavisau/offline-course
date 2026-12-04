fn fits_on_tag(name: &String) -> bool {
    name.len() <= 10
}

fn main() {
    let guest = String::from("Charlotte");
    let fits = fits_on_tag(&guest);
    println!("{guest} fits: {fits}");
}
