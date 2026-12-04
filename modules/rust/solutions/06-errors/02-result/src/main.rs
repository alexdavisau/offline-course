// Write withdraw and show here, above main.
fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {
    if amount == 0 {
        return Err(String::from("the amount must be more than 0"));
    }
    if amount > balance {
        return Err(format!("not enough money: the balance is {balance}"));
    }
    Ok(balance - amount)
}

fn show(balance: u32, amount: u32) {
    match withdraw(balance, amount) {
        Ok(left) => println!("took {amount}, {left} left"),
        Err(e) => println!("refused: {e}"),
    }
}

fn main() {
    show(100, 30);
    show(50, 80);
    show(20, 0);
    show(45, 45);
}
