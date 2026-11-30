class Item:
    def __init__(self, name, cents, qty):
        self.name = name
        self.cents = cents
        self.qty = qty
        self.cost = cents * qty

    # Add __str__ here.


print(Item("Pizza", 1850, 2))
print(Item("Garlic bread", 650, 1))
