// Write by_time and by_closeness here, above main.
fn by_time(runners: &mut Vec<(String, u32)>) {
    runners.sort_by_key(|r| r.1);
}

fn by_closeness(runners: &mut Vec<(String, u32)>, target: u32) {
    runners.sort_by_key(|r| {
        if r.1 > target {
            r.1 - target
        } else {
            target - r.1
        }
    });
}

fn main() {
    let mut runners = vec![
        (String::from("Ana"), 312),
        (String::from("Ben"), 298),
        (String::from("Cy"), 305),
        (String::from("Dee"), 330),
    ];
    by_time(&mut runners);
    println!("{:?}", runners);
    by_closeness(&mut runners, 320);
    println!("{:?}", runners);
}
