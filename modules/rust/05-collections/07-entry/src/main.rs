use std::collections::HashMap;

const SONG: &str = "row row row your boat
gently down the stream
merrily merrily merrily merrily
life is but a dream";

// Write the function word_counts here, above main.

fn main() {
    let counts = word_counts(SONG);
    println!("{:?}", counts.get("row"));
    println!("{:?}", counts.get("merrily"));
    println!("{:?}", counts.get("oars"));
    println!("{} different words", counts.len());
}
