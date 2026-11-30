# Project: the bill from a CSV file. The lesson has the brief.
import csv

orders_file = "orders.csv"
receipt_file = "receipt.txt"


def format_line(quantity, name, cost):
    """One receipt line for an item: quantity, name and cost, with its bulk or many tag."""
    if quantity >= 10:
        tag = " (bulk)"
    elif quantity >= 5:
        tag = " (many)"
    else:
        tag = ""
    return f"{quantity} x {name}: {cost} cents{tag}"


def apply_discount(total):
    """The discount in cents: 10% off when the total is $50 (5000 cents) or more."""
    if total >= 5000:
        return total // 10
    return 0


# 1. Read orders_file with the csv module, skipping the header and free items.
with open(orders_file, encoding="utf-8", newline="") as f:
    rows = list(csv.reader(f))
lines = []
total = 0
for name, price, quantity in rows[1:]:
    price = int(price)
    quantity = int(quantity)
    if price == 0:
        continue
    cost = price * quantity
    total = total + cost
    lines.append(format_line(quantity, name, cost))

# 2. Write receipt_file: the item lines, then Total, Discount and To pay.
discount = apply_discount(total)
to_pay = total - discount
lines.append(f"Total: ${total // 100} and {total % 100} cents")
if discount:
    lines.append(f"Discount: {discount} cents")
else:
    lines.append("Discount: none")
lines.append(f"To pay: ${to_pay // 100} and {to_pay % 100} cents")
with open(receipt_file, "w", encoding="utf-8") as f:
    for line in lines:
        f.write(line + "\n")

# 3. Print how many lines were written.
print(f"Wrote {len(lines)} lines")
