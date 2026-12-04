// Define the struct Shift and the function pay here, above main.
struct Shift {
    worker: String,
    hours: u32,
    rate: u32,
}

fn pay(shift: &Shift) -> u32 {
    shift.hours * shift.rate
}

fn main() {
    // Make shift here: Mia works 6 hours at $32 an hour.
    let shift = Shift { worker: String::from("Mia"), hours: 6, rate: 32 };
    println!("{} earns ${}", shift.worker, pay(&shift));
}
