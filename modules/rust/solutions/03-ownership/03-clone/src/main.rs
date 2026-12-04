fn main() {
    let original = String::from("Draft 1: the plan");
    // Keep original as it is, and make backup a copy of it.
    let backup = original.clone();
    println!("original: {original}");
    println!("backup: {backup}");
}
