// The parking fee in cents for a stay of `minutes`: the first hour is
// free, then 300 cents for each hour, or part of an hour, after it.
fn fee(minutes: u32) -> u32 {
    if minutes <= 60 {
        return 0;
    }
    let hours = (minutes - 60 + 59) / 60;
    hours * 300
}

fn main() {
    for minutes in [45, 90, 200] {
        println!("{minutes} minutes: {} cents", fee(minutes));
    }
}

// Write your tests below.
