// Write airline, number and last_three here, above main.
fn airline(flight: &str) -> &str {
    &flight[..2]
}

fn number(flight: &str) -> &str {
    &flight[2..]
}

fn last_three(readings: &[i32]) -> &[i32] {
    &readings[readings.len() - 3..]
}

fn main() {
    let flight = String::from("QF0418");
    let readings = [21, 23, 26, 24, 19];
    println!("{} {}", airline(&flight), number(&flight));
    println!("{:?}", last_three(&readings));
}
