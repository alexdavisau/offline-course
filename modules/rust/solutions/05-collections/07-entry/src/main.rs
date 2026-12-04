use std::collections::HashMap;

const SONG: &str = "row row row your boat
gently down the stream
merrily merrily merrily merrily
life is but a dream";

// Write the function word_counts here, above main.
fn word_counts(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = word_counts(SONG);
    println!("{:?}", counts.get("row"));
    println!("{:?}", counts.get("merrily"));
    println!("{:?}", counts.get("oars"));
    println!("{} different words", counts.len());
}
