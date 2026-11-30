"""Helpers for showing money."""


def dollars(cents):
    """Cents as dollars, with a dollar sign and two decimal places: 1850 gives $18.50."""
    return f"${cents / 100:.2f}"
