# Project: split the bill per person. The lesson has the brief.
# Each order is (person, item, price in cents, quantity).
orders = [
    ("Mia", "Pizza", 1850, 1),
    ("Sam", "Lemonade", 425, 2),
    ("Mia", "Garlic bread", 650, 1),
    ("Ava", "Pasta", 1700, 1),
    ("Sam", "Tiramisu", 1200, 1),
    ("Ava", "Tap water", 0, 2),
]

# 1. Make owes: each person's total, in cents.
owes = {}
dearest = None
for person, item, price, quantity in orders:
    if person not in owes:
        owes[person] = 0
    owes[person] = owes[person] + price * quantity
    if dearest is None or price * quantity > dearest[2]:
        dearest = (person, item, price * quantity)

# 2. One line per person, in name order.
for person in sorted(owes):
    cents = owes[person]
    print(f"{person} owes ${cents // 100} and {cents % 100} cents")

# 3. How many people ordered.
print(f"People: {len(owes)}")

# 4. The dearest single order.
print(f"Dearest order: {dearest[1]} for {dearest[0]}")
