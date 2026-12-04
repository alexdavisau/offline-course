// Write ConfigError, its describe method and parse_setting here, above show.
#[derive(Debug)]
enum ConfigError {
    MissingEquals,
    UnknownKey(String),
    BadNumber(String),
}

impl ConfigError {
    fn describe(&self) -> String {
        match self {
            ConfigError::MissingEquals => String::from("no = in the line"),
            ConfigError::UnknownKey(key) => format!("unknown key {key}"),
            ConfigError::BadNumber(text) => format!("bad number {text}"),
        }
    }
}

fn parse_setting(line: &str) -> Result<(String, u32), ConfigError> {
    let (key, value) = line.split_once('=').ok_or(ConfigError::MissingEquals)?;
    let key = key.trim();
    let value = value.trim();
    if key != "width" && key != "height" {
        return Err(ConfigError::UnknownKey(key.to_string()));
    }
    match value.parse::<u32>() {
        Ok(n) => Ok((key.to_string(), n)),
        Err(_) => Err(ConfigError::BadNumber(value.to_string())),
    }
}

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
