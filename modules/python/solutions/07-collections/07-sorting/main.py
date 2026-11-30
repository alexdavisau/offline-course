orders = [
    {"name": "Mia", "item": "Latte", "cents": 550},
    {"name": "Sam", "item": "Scone", "cents": 450},
    {"name": "Ava", "item": "Chai", "cents": 520},
    {"name": "Leo", "item": "Brownie", "cents": 600},
]

# Define by_cents, then make cheapest_first and dearest_first.


def by_cents(order):
    return order["cents"]


cheapest_first = sorted(orders, key=by_cents)
dearest_first = sorted(orders, key=by_cents, reverse=True)

print(cheapest_first[0]["item"])
print(dearest_first[0]["item"])
