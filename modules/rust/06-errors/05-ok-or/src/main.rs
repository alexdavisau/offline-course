// Write setting here, above show.

fn show(line: &str) {
    match setting(line) {
        Ok((name, value)) => println!("{name} is {value}"),
        Err(e) => println!("skipped {line}: {e}"),
    }
}

fn main() {
    show("volume=7");
    show(" theme = dark ");
    show("mute");
    show("=4");
    show("speed=");
}
