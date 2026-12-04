// Write ConfigError, its describe method and parse_setting here, above show.

fn show(line: &str) {
    match parse_setting(line) {
        Ok((key, n)) => println!("{key} set to {n}"),
        Err(e) => println!("error: {}", e.describe()),
    }
}

fn main() {
    println!("{:?}", parse_setting("width"));
    show("width=80");
    show("height = 24");
    show("colour=blue");
    show("height=tall");
    show("depth");
}
