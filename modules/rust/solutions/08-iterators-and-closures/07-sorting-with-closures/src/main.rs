// Write rank here, above main.
fn rank(scores: &mut Vec<(String, u32)>) {
    scores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
}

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
