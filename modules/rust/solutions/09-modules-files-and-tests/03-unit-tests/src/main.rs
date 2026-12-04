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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_hour_is_free() {
        assert_eq!(fee(60), 0);
    }

    #[test]
    fn whole_hours() {
        assert_eq!(fee(180), 600);
    }

    #[test]
    fn part_of_an_hour_costs_a_full_hour() {
        assert_eq!(fee(61), 300);
    }
}
