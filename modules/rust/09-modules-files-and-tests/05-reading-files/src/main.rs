// Counts the notes in a text: every line that isn't blank.
fn count_notes(text: &str) -> usize {
    text.lines().filter(|line| !line.trim().is_empty()).count()
}

fn main() {
    let path = "notes.txt";
    // Read the file at path. Print how many notes it has, or why it
    // can't be read.
}
