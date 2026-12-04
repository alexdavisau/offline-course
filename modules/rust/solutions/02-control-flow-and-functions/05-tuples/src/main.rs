// Write the function hours_and_minutes here, above main.
fn hours_and_minutes(minutes: u32) -> (u32, u32) {
    (minutes / 60, minutes % 60)
}

fn main() {
    let film = 135;
    // Call hours_and_minutes with film, unpack what it gives, and print it.
    let (hours, mins) = hours_and_minutes(film);
    println!("{film} minutes is {hours} h {mins} min");
}
