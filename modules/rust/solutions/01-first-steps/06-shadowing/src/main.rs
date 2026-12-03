fn main() {
    let width = 6;
    println!("before: {width}");
    // Make a new width here: three times the old one, then 4 more.
    let width = width * 3;
    let width = width + 4;
    println!("after: {width}");
}
