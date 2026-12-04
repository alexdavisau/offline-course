// Counts the notes in a text: every line that isn't blank.
fn count_notes(text: &str) -> usize {
    text.lines().filter(|line| !line.trim().is_empty()).count()
}

fn main() {
    let path = "notes.txt";
    // Read the file at path. Print how many notes it has, or why it
    // can't be read.
    match std::fs::read_to_string(path) {
        Ok(text) => println!("{path} has {} notes", count_notes(&text)),
        Err(error) => println!("can't read {path}: {error}"),
    }
}
