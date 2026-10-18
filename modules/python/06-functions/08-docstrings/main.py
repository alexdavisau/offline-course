def cents_to_text(cents):
    return f"${cents // 100} and {cents % 100} cents"


help(cents_to_text)
print(cents_to_text(5445))
