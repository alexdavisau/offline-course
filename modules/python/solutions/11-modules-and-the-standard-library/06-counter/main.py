from collections import Counter

orders = ["Latte", "Flat white", "Latte", "Chai", "Mocha", "Latte", "Flat white", "Chai", "Latte", "Flat white", "Long black"]

# Import Counter at the top, then make counts, top_two and chai.
counts = Counter(orders)
top_two = [name for name, count in counts.most_common(2)]
chai = counts["Chai"]

print(top_two, chai)
