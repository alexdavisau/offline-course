// Write airline, number and last_three here, above main.

fn main() {
    let flight = String::from("QF0418");
    let readings = [21, 23, 26, 24, 19];
    println!("{} {}", airline(&flight), number(&flight));
    println!("{:?}", last_three(&readings));
}
