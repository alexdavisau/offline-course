// Project: fix the borrow errors. The lesson has the brief.
// Keep the marker lines (// ----- fix 1 ----- and the rest) as they are.

// ----- fix 1 -----
// The library keeps one copy of a book and lends out another.
fn keep_and_lend(book: String) -> (String, String) {
    let lent = book;
    (book, lent)
}

// ----- fix 2 -----
// A title longer than 12 bytes goes on shelf B.
fn is_long(title: String) -> bool {
    title.len() > 12
}

fn shelf_label(title: String) -> String {
    let mut label = String::from("Shelf A: ");
    if is_long(title) {
        label = String::from("Shelf B: ");
    }
    label.push_str(&title);
    label
}

// ----- fix 3 -----
// Adds the due date to the end of a note.
fn add_due_date(note: &String) {
    note.push_str(" (due Friday)");
}

// ----- fix 4 -----
// Builds a reminder for a borrower.
fn reminder(name: &str) -> String {
    let mut text = String::from("Dear ");
    let start = &mut text;
    let end = &mut text;
    start.push_str(name);
    end.push_str(", your book is due.");
    text
}

// ----- fix 5 -----
// A card looks like LIB-0042: the number is everything after LIB-.
fn card_number(card: &str) -> &str {
    let code = card.to_string();
    &code[4..]
}

// ----- main -----
fn main() {
    let (kept, lent) = keep_and_lend(String::from("Emma"));
    println!("kept: {kept}, lent: {lent}");
    println!("{}", shelf_label(String::from("Dune")));
    println!("{}", shelf_label(String::from("Pride and Prejudice")));
    let mut note = String::from("Return Emma");
    add_due_date(&mut note);
    println!("{note}");
    println!("{}", reminder("Sam"));
    println!("card {}", card_number("LIB-0042"));
}
