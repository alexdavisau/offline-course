// greet: says hello to the name given, from the city given if there is one.

fn main() {
    // Read the command-line arguments here.
    let args: Vec<String> = std::env::args().collect();
    match args.get(1) {
        None => println!("usage: greet <name> [city]"),
        Some(name) => match args.get(2) {
            Some(city) => println!("Hello, {name} from {city}!"),
            None => println!("Hello, {name}!"),
        },
    }
}
