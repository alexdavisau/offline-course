# Project: an aligned receipt. The lesson has the brief.
# Each line is name,price in cents,quantity, typed by hand.
lines = [
    "pizza margherita,1850,2",
    "  garlic bread ,650,1",
    "lemonade,425,4",
    "tiramisu,1200,1",
]

# Print the receipt here.
rule = "-" * 30
print(f"{'Item':<16}{'Qty':>5}{'Cost':>9}")
print(rule)
total = 0
for line in lines:
    parts = line.split(",")
    name = parts[0].strip().title()[:16]
    quantity = int(parts[2])
    cost = int(parts[1]) * quantity
    total = total + cost
    print(f"{name:<16}{quantity:>5}{cost / 100:>9.2f}")
print(rule)
print(f"{'Total':<21}{total / 100:>9.2f}")
