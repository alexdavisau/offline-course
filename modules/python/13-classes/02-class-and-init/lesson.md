+++
key = "class-and-init"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Defining a class: __init__ and self

## Concept

`class Name:` starts a class, and the functions indented under it belong to it. One function has a special name, `__init__` (two underscores each side). Python calls it whenever you make an object, to set the object up.

Its first parameter, by convention `self`, is the new object. `self.size = size` stores a value as an attribute on it. The other parameters are what you pass when you make one: for `def __init__(self, size, colour):`, you write `Box(3, "red")`, and Python fills in `self` for you.

Outside the class, read an attribute with a dot: `box.size`.

Class names are written in CapitalisedWords, so they stand out from functions and variables.

## Example

```python
class Room:
    def __init__(self, name, seats):
        self.name = name
        self.seats = seats
        self.booked = False

big = Room("Hall", 120)
print(big.name, big.seats, big.booked)
```

Output:

```
Hall 120 False
```

`booked` isn't passed in: every new room starts unbooked.

## Try it

In `main.py`, define a class `Item` whose `__init__` takes a `name`, a price in cents and a quantity (in that order), and stores them as the attributes `name`, `cents` and `qty`. Also store `cost`: the price times the quantity.

Then, below the class, make `pizza`: an `Item` named `"Pizza"`, at 1850 cents, quantity 2. The starter prints its attributes.

Press **Run**, then **Check**. The check also makes its own items. Press **Reset** to go back to the starting file.

## Hint

Inside `__init__`, every attribute needs `self.` in front: `self.cost = cents * qty`.

## Check

The check makes `Item`s of its own (including a quantity of 0), and each must have the right `name`, `cents`, `qty` and `cost`, the last as a whole number. `pizza` must be an `Item` with the values from the lesson.
