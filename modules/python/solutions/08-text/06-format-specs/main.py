# Define row(name, cents) here. It returns one line of the receipt.
def row(name, cents):
    return f"{name:<12}{cents / 100:>8.2f}"


print(row("Pizza", 1850))
print(row("Tap water", 0))
print(row("Banquet", 123456))
