// Write numbered here, above main.

const NOTES: &str = "buy milk\n\ncall Sam\n   \npay rent";

fn main() {
    let lines = numbered(NOTES);
    for line in lines {
        println!("{line}");
    }
}
