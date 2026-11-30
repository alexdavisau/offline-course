"""Checks one goal of the bill-classes project, named by the first argument."""

import contextlib
import dataclasses
import io
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")
goal = sys.argv[1]

BILLS = [
    (10, [("Ava", "Pizza", 1850, 2), ("Mia", "Pasta", 1600), ("Leo", "Salad", 1150), ("Leo", "Juice", 200)]),
    (0, []),
    (15, [("Zoe", "Soup", 999), ("Abe", "Bread", 400, 3), ("Zoe", "Tea", 450, 2), ("Abe", "Cake", 0), ("Ivy", "Water", 100, 7)]),
    (12, [("Kim", "Noodles", 1795), ("Raj", "Noodles", 1795)]),
]


def expect(tip, rows):
    sub = sum(r[2] * (r[3] if len(r) > 3 else 1) for r in rows)
    owes = {}
    for r in rows:
        owes[r[0]] = owes.get(r[0], 0) + r[2] * (r[3] if len(r) > 3 else 1)
    total = sub + sub * tip // 100
    return sub, total, owes, f"Bill: {len(rows)} orders, {len(owes)} people, total ${total / 100:.2f}"


def describe(tip, rows):
    if not rows:
        return f"an empty Bill({tip})"
    return f"Bill({tip}) with " + ", ".join(f"Order{r!r}" for r in rows)


def make(m, tip, rows):
    bill = m.Bill(tip)
    for r in rows:
        bill.add(m.Order(*r))
    return bill


def check(m):
    Order = getattr(m, "Order", None)
    if goal == "order" or not isinstance(Order, type) or not dataclasses.is_dataclass(Order):
        if not isinstance(Order, type) or not dataclasses.is_dataclass(Order):
            return "define Order as a dataclass: @dataclass above class Order:"
        fields = dataclasses.fields(Order)
        if [f.name for f in fields] != ["person", "item", "cents", "qty"] or fields[3].default != 1:
            return "Order's fields should be person, item, cents and qty, in that order, with qty defaulting to 1"
        for r in BILLS[2][1]:
            got = Order(*r).cost()
            if got != r[2] * (r[3] if len(r) > 3 else 1) or type(got) is not int:
                return f"Order{r!r}.cost() gave back {got!r}, which isn't right"
        if goal == "order":
            return None
    Bill = getattr(m, "Bill", None)
    if not isinstance(Bill, type):
        return "define a class named Bill"
    need = {"total": ("add", "subtotal", "total"), "owes": ("add", "owes"), "str": ("add", "__str__"), "separate": ("add", "subtotal")}[goal]
    for name in need:
        if name not in vars(Bill):
            return f"Bill has no method {name}: define it inside the class, with self first"
    for tip, rows in BILLS:
        sub, total, owes, line = expect(tip, rows)
        what = describe(tip, rows)
        bill = make(m, tip, rows)
        if goal == "total":
            for name, want in (("subtotal", sub), ("total", total)):
                got = getattr(bill, name)()
                if got != want or type(got) is not int:
                    return f"for {what}, {name}() gave back {got!r}, which isn't right"
        elif goal == "owes":
            got = bill.owes()
            if got != owes:
                return f"for {what}, owes() gave back {got!r}, which isn't right"
        elif goal == "str":
            got = str(bill)
            if got != line:
                return f"for {what}, str() is {got!r}, which isn't right — check the spacing and two decimal places"
    if goal == "separate":
        first = make(m, 10, BILLS[0][1])
        second = make(m, 0, [])
        second.add(m.Order("Solo", "Tea", 450))
        third = m.Bill()
        if (first.subtotal(), second.subtotal(), third.subtotal()) != (expect(10, BILLS[0][1])[0], 450, 0):
            return "adding orders to one bill changed another: make the list of orders in __init__, with self.orders = []"
    return None


m = checkkit.load_module(path)
try:
    with contextlib.redirect_stdout(io.StringIO()):
        problem = check(m)
except Exception as error:  # noqa: BLE001 - a learner's method raising is a fail with its message
    problem = f"something raised {type(error).__name__}: {error}"
checkkit.report([problem] if problem else [])
