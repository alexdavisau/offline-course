// Write setting here, above show.
fn setting(line: &str) -> Result<(String, String), String> {
    let (name, value) = line.split_once('=').ok_or(String::from("no = sign"))?;
    let name = name.trim();
    let value = value.trim();
    if name.is_empty() {
        return Err(String::from("the name is empty"));
    }
    if value.is_empty() {
        return Err(String::from("the value is empty"));
    }
    Ok((name.to_string(), value.to_string()))
}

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
