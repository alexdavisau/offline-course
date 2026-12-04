// Write numbered here, above main.
fn numbered(text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            if line.trim().is_empty() {
                None
            } else {
                Some(format!("{}: {}", i + 1, line))
            }
        })
        .collect()
}

const NOTES: &str = "buy milk\n\ncall Sam\n   \npay rent";

fn main() {
    let lines = numbered(NOTES);
    for line in lines {
        println!("{line}");
    }
}
