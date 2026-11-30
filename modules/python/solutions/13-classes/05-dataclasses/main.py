# Import dataclass, then define Order here.
from dataclasses import dataclass


@dataclass
class Order:
    person: str
    item: str
    cents: int
    qty: int = 1

    def cost(self):
        return self.cents * self.qty


ava = Order("Ava", "Pizza", 1850, 2)
mia = Order("Mia", "Soup", 950)
print(ava, ava.cost())
print(mia, mia.cost())
