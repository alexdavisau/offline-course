// Project: receipt maths. The lesson has the brief.

// Write line_cost, discount and split here, above main.
fn line_cost(price: u32, qty: u32) -> u32 {
    price * qty
}

fn discount(total: u32) -> u32 {
    if total >= 5000 {
        total / 10
    } else {
        0
    }
}

fn split(to_pay: u32, friends: u32) -> (u32, u32) {
    let share = friends * 100;
    (to_pay / share, to_pay % share)
}

fn main() {
    // 1. The three items: a name, a price in cents and a quantity for each.
    let item_1 = "Pizza";
    let price_1 = 1850;
    let qty_1 = 2;
    let item_2 = "Garlic bread";
    let price_2 = 650;
    let qty_2 = 1;
    let item_3 = "Lemonade";
    let price_3 = 425;
    let qty_3 = 4;
    let friends = 4;

    // 2. Work out each line's cost, and the total.
    let cost_1 = line_cost(price_1, qty_1);
    let cost_2 = line_cost(price_2, qty_2);
    let cost_3 = line_cost(price_3, qty_3);
    let total = cost_1 + cost_2 + cost_3;

    // 3. Work out the discount, and what's left to pay.
    let off = discount(total);
    let to_pay = total - off;

    // 4. Split what's left to pay between the friends.
    let (each, left_over) = split(to_pay, friends);

    // 5. Print the receipt.
    println!("{qty_1} x {item_1}: {cost_1} cents");
    println!("{qty_2} x {item_2}: {cost_2} cents");
    println!("{qty_3} x {item_3}: {cost_3} cents");
    println!("Total: ${} and {} cents", total / 100, total % 100);
    if off == 0 {
        println!("Discount: none");
    } else {
        println!("Discount: {off} cents");
    }
    println!("To pay: ${} and {} cents", to_pay / 100, to_pay % 100);
    println!("Each of {friends} friends pays ${each}");
    println!("Left over: {left_over} cents");
}
