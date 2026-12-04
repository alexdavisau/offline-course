fn main() {
    let entry = "cron: nightly backup started";
    // Split entry at ": " with if let, then print one line.
    if let Some((source, message)) = entry.split_once(": ") {
        println!("{source} says {message}");
    } else {
        println!("no source: {entry}");
    }
}
