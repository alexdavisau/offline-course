// Write the functions total and count_between here, above main.

fn main() {
    let steps = vec![4200, 11050, 8000, 9999, 15000];
    println!("total {}", total(&steps));
    println!("{} days from 8000 to 12000", count_between(&steps, 8000, 12000));
}
