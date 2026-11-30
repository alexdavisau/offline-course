orders = [
    {"name": "Mia", "item": "Latte", "cents": 550},
    {"name": "Sam", "item": "Scone", "cents": 450},
    {"name": "Ava", "item": "Chai", "cents": 520},
]

# Print one line per order, then how many cost 500 cents or more.
dear = 0
for order in orders:
    print(f"{order['item']} for {order['name']}")
    if order["cents"] >= 500:
        dear = dear + 1
print(f"Dear orders: {dear}")
