// Write the function score_row here, above main.
fn score_row(player: &str, points: u32) -> String {
    let mut name = player.trim().to_uppercase();
    if name.is_empty() {
        name = "?".to_string();
    }
    format!("{:<10}{:>5}", name, points)
}

fn main() {
    println!("|{}|", score_row("  kim ", 340));
    println!("|{}|", score_row("Ngaio", 1205));
    println!("|{}|", score_row("   ", 0));
}
