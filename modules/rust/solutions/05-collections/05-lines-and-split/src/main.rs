// Keep NOTES as it is: the check uses other texts too.
const NOTES: &str = "buy milk and eggs

call the plumber

water the ferns";

// Write the functions count_lines and count_words here, above main.
fn count_lines(text: &str) -> u32 {
    let mut count = 0;
    for line in text.lines() {
        if !line.trim().is_empty() {
            count += 1;
        }
    }
    count
}

fn count_words(text: &str) -> u32 {
    let mut count = 0;
    for _ in text.split_whitespace() {
        count += 1;
    }
    count
}

fn main() {
    println!("{} lines, {} words", count_lines(NOTES), count_words(NOTES));
}
