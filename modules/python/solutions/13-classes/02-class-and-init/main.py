# Define the Item class here.
class Item:
    def __init__(self, name, cents, qty):
        self.name = name
        self.cents = cents
        self.qty = qty
        self.cost = cents * qty


# Then make pizza.
pizza = Item("Pizza", 1850, 2)

print(pizza.name, pizza.cents, pizza.qty, pizza.cost)
