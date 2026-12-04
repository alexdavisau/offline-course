// Write the function multiples here, above main.

fn main() {
    let fours = multiples(4, 20);
    println!("{:?}", fours);
    println!("{} of them, the second is {}", fours.len(), fours[1]);
}
