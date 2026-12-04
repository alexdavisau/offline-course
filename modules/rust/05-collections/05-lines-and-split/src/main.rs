// Keep NOTES as it is: the check uses other texts too.
const NOTES: &str = "buy milk and eggs

call the plumber

water the ferns";

// Write the functions count_lines and count_words here, above main.

fn main() {
    println!("{} lines, {} words", count_lines(NOTES), count_words(NOTES));
}
