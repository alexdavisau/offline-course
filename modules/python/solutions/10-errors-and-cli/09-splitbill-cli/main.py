# Project: the splitbill command. The lesson has the brief.
import argparse
import csv
import sys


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


def money(cents):
    """Cents shown as dollars and cents: $76 and 50 cents."""
    return f"${cents // 100} and {cents % 100} cents"


# Write main() here, and call it under if __name__ == "__main__":
def main():
    parser = argparse.ArgumentParser(prog="splitbill", description="Split a bill from a CSV of orders.")
    parser.add_argument("orders", nargs="?", default="orders.csv")
    parser.add_argument("--people", type=int, default=1)
    parser.add_argument("--tip", type=int, default=0)
    args = parser.parse_args()
    if args.people < 1:
        parser.error("--people must be 1 or more")

    try:
        with open(args.orders, encoding="utf-8", newline="") as f:
            rows = list(csv.reader(f))
    except FileNotFoundError:
        sys.exit(f"splitbill: can't find {args.orders}")

    total = 0
    line_number = 1
    for row in rows[1:]:
        line_number = line_number + 1
        try:
            price = int(row[1])
            quantity = int(row[2])
        except ValueError:
            sys.exit(f"splitbill: line {line_number} of {args.orders}: the price and quantity must be whole numbers")
        if price == 0:
            continue
        cost = price * quantity
        total = total + cost
        print(format_line(quantity, row[0], cost))

    discount = apply_discount(total)
    after = total - discount
    tip = after * args.tip // 100
    to_pay = after + tip
    print(f"Total: {money(total)}")
    print(f"Discount: {discount} cents" if discount else "Discount: none")
    print(f"Tip: {tip} cents" if tip else "Tip: none")
    print(f"To pay: {money(to_pay)}")
    print(f"Each of {args.people} pays {to_pay // args.people} cents")


if __name__ == "__main__":
    main()
