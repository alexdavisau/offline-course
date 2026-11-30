# Project: the splitbill command. The lesson has the brief.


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
