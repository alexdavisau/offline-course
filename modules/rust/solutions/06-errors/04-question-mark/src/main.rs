use std::num::ParseIntError;

// Gives width times height for a size such as "3x4".
fn area(size: &str) -> Result<u32, ParseIntError> {
    // A size with no x is split into the whole text and an empty
    // height, which parse refuses.
    let (width, height) = match size.split_once('x') {
        Some(parts) => parts,
        None => (size, ""),
    };
    // Parse width and height with ?, then give back their product.
    let width: u32 = width.trim().parse()?;
    let height: u32 = height.trim().parse()?;
    Ok(width * height)
}

// Write total_area here.
fn total_area(first: &str, second: &str) -> Result<u32, ParseIntError> {
    Ok(area(first)? + area(second)?)
}

fn show(first: &str, second: &str) {
    match total_area(first, second) {
        Ok(total) => println!("{first} and {second}: {total}"),
        Err(e) => println!("{first} and {second}: {e}"),
    }
}

fn main() {
    show("3x4", "2x5");
    show("10 x 2", "1x1");
    show("3x", "2x2");
    show("4x4", "big");
}
