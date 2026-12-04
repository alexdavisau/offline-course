// Write rank here, above main.

fn main() {
    let mut scores = vec![
        (String::from("Tia"), 72),
        (String::from("Ali"), 90),
        (String::from("Raj"), 72),
        (String::from("Bea"), 85),
    ];
    rank(&mut scores);
    for (name, score) in &scores {
        println!("{name} {score}");
    }
}
