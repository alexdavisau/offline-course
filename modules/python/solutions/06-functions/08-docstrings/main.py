def cents_to_text(cents):
    """Turn an amount in cents into text: dollars, then the cents left over."""
    return f"${cents // 100} and {cents % 100} cents"


help(cents_to_text)
print(cents_to_text(5445))
