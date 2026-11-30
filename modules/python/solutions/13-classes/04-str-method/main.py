class Item:
    def __init__(self, name, cents, qty):
        self.name = name
        self.cents = cents
        self.qty = qty
        self.cost = cents * qty

    # Add __str__ here.
    def __str__(self):
        return f"{self.qty} x {self.name}: ${self.cost / 100:.2f}"


print(Item("Pizza", 1850, 2))
print(Item("Garlic bread", 650, 1))
