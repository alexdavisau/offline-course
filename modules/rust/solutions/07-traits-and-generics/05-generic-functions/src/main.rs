// Write largest here.
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for item in items {
        if *item > best {
            best = *item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[4, 17, 9]));
    println!("{}", largest(&[0.5, -3.0, 2.25]));
    println!("{}", largest(&['k', 'z', 'a']));
}
