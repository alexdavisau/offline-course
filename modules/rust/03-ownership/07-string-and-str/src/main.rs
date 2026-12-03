fn label(item: &String) -> String {
    let mut text = "Item: ".to_string();
    text.push_str(item);
    text
}

fn main() {
    let fruit = String::from("mango");
    println!("{}", label(&fruit));
    println!("{}", label("kiwi"));
}
