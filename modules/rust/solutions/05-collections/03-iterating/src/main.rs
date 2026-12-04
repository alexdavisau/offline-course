// Write the functions total and count_between here, above main.
fn total(values: &[u32]) -> u32 {
    let mut sum = 0;
    for x in values {
        sum += *x;
    }
    sum
}

fn count_between(values: &[u32], low: u32, high: u32) -> u32 {
    let mut count = 0;
    for x in values {
        if *x >= low && *x <= high {
            count += 1;
        }
    }
    count
}

fn main() {
    let steps = vec![4200, 11050, 8000, 9999, 15000];
    println!("total {}", total(&steps));
    println!("{} days from 8000 to 12000", count_between(&steps, 8000, 12000));
}
