# Project: the bill from a CSV file. The lesson has the brief.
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

# 2. Write receipt_file: the item lines, then Total, Discount and To pay.

# 3. Print how many lines were written.
