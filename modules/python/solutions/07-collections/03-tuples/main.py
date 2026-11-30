order = ("Mocha", 550, 2)

# Unpack order into name, price and quantity here, then make cost.
name, price, quantity = order
cost = price * quantity

print(f"{quantity} x {name}: {cost} cents")
