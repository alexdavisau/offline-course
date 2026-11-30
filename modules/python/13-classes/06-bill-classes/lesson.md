+++
key = "bill-classes"
work_area = "editor"
editable = ["main.py"]
project = true
builds_on = ["dicts", "per-person-split", "class-and-init", "defining-methods", "str-method", "dataclasses"]

[check]
type = "criteria"

[[check.items]]
name = "Order is a dataclass with cost()"
[check.items.check]
type = "python"
script = "check.py"
args = ["order"]
timeout_secs = 15

[[check.items]]
name = "Bill adds orders and totals them, tip included"
[check.items.check]
type = "python"
script = "check.py"
args = ["total"]
timeout_secs = 15

[[check.items]]
name = "Bill knows what each person owes"
[check.items.check]
type = "python"
script = "check.py"
args = ["owes"]
timeout_secs = 15

[[check.items]]
name = "a Bill prints as a summary"
[check.items.check]
type = "python"
script = "check.py"
args = ["str"]
timeout_secs = 15

[[check.items]]
name = "two bills keep their own orders"
[check.items.check]
type = "python"
script = "check.py"
args = ["separate"]
timeout_secs = 15

[run]
python = "main.py"
+++
# Project: a bill made of classes

## Concept

This is the chapter's project. There's no new idea in it. In "Project: split the bill per person" you split a shared bill with a list of tuples and a dict. Here you'll build the same kind of bill as two classes, so the data and the code that works on it travel together, and a second bill can't get mixed up with the first.

## Example

One step, on different data: a class that keeps its own list, so two objects never share one.

```python
class Playlist:
    def __init__(self, name):
        self.name = name
        self.songs = []

    def add(self, song):
        self.songs.append(song)

road = Playlist("Road trip")
sleep = Playlist("Sleep")
road.add("Highway")
print(len(road.songs), len(sleep.songs))
```

Output: `1 0`. The list is made in `__init__`, so each playlist gets a new one.

## Try it

In `main.py`, define:

1. a dataclass `Order` with `person`, `item`, `cents` and `qty` (an `int` defaulting to 1), and a method `cost()`, as in "Less typing: dataclasses";
2. a class `Bill`, made as `Bill(tip_percent)` (a whole-number percentage, defaulting to 0), with these methods:
   - `add(order)`: adds an `Order` to the bill;
   - `subtotal()`: the cost of every order added up, in cents;
   - `total()`: the subtotal plus the tip, rounded down to the cent, a whole number;
   - `owes()`: a dict of each person's name and the cost of their own orders, in cents (the tip isn't split);
   - `__str__`: `Bill: 4 orders, 3 people, total $73.15` (a whole number of orders and people, and the total with two decimal places).

The starter makes a bill and prints it. **Run** should print:

```
Bill: 4 orders, 3 people, total $73.15
{'Ava': 3700, 'Mia': 1600, 'Leo': 1350}
```

Goals tick off one at a time. Press **Reset** to go back to the starting file.

## Hint

Start the list of orders in `__init__`: `self.orders = []`. `__str__` can call the other methods: the number of people is how many keys `self.owes()` has.

## Check

Five named goals, each checked by making the check's own orders and bills (an empty bill, a tip that needs rounding down, a person with several orders):

- **Order is a dataclass with cost():** the fields in order, `qty` defaulting to 1, and `cost()` right.
- **Bill adds orders and totals them, tip included:** `subtotal()` and `total()` right, as whole numbers.
- **Bill knows what each person owes:** `owes()` gives exactly each person and their cents.
- **a Bill prints as a summary:** `str()` of a bill is the exact line (the check's bills always have 0 or several orders and people, so the plurals are always right).
- **two bills keep their own orders:** adding to one bill doesn't change another.

No message shows a right value.

It draws on: Dictionaries in Python; Project: split the bill per person; Defining a class: __init__ and self; Methods: functions that belong to a class; How an object prints: __str__; and Less typing: dataclasses.
