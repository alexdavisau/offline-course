fn main() {
    let table = 7;
    let last = 4;
    // Print one line of the times table for each number from 1 to last.
    for n in 1..=last {
        println!("{table} x {n} = {}", table * n);
    }
}
