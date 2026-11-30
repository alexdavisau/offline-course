# Project: a bill made of classes. The lesson has the brief.
from dataclasses import dataclass


# 1. The Order dataclass.
@dataclass
class Order:
    person: str
    item: str
    cents: int
    qty: int = 1

    def cost(self):
        return self.cents * self.qty


# 2. The Bill class.
class Bill:
    def __init__(self, tip_percent=0):
        self.tip_percent = tip_percent
        self.orders = []

    def add(self, order):
        self.orders.append(order)

    def subtotal(self):
        cents = 0
        for order in self.orders:
            cents = cents + order.cost()
        return cents

    def total(self):
        subtotal = self.subtotal()
        return subtotal + subtotal * self.tip_percent // 100

    def owes(self):
        each = {}
        for order in self.orders:
            each[order.person] = each.get(order.person, 0) + order.cost()
        return each

    def __str__(self):
        people = len(self.owes())
        return f"Bill: {len(self.orders)} orders, {people} people, total ${self.total() / 100:.2f}"


bill = Bill(10)
bill.add(Order("Ava", "Pizza", 1850, 2))
bill.add(Order("Mia", "Pasta", 1600))
bill.add(Order("Leo", "Salad", 1150))
bill.add(Order("Leo", "Juice", 200))
print(bill)
print(bill.owes())
