fn main() {
    let morning = 12;
    let noon = 25;
    let night = 7;

    // Print the title line, then one row for each reading.
    println!("Temperature table");
    let fahrenheit = morning as f64 * 9.0 / 5.0 + 32.0;
    println!("{} C = {:.1} F", morning, fahrenheit);
    let fahrenheit = noon as f64 * 9.0 / 5.0 + 32.0;
    println!("{} C = {:.1} F", noon, fahrenheit);
    let fahrenheit = night as f64 * 9.0 / 5.0 + 32.0;
    println!("{} C = {:.1} F", night, fahrenheit);
}
