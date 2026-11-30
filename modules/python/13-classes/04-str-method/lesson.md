+++
key = "str-method"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# How an object prints: __str__

## Concept

Print an object of your own class and you get something like `<__main__.Seat object at 0x7f3a…>`: its class and where it is in memory. Useful to Python, not to a reader.

A method named `__str__` fixes that. Give it just `self`, and have it **return** the text the object should show. `print(obj)`, `str(obj)` and an f-string `{obj}` all call it.

Names with two underscores each side, such as `__init__` and `__str__`, are called **dunder** methods ("double underscore"). You don't call them yourself; Python calls them at the right moment.

## Example

```python
class Seat:
    def __init__(self, row, number):
        self.row = row
        self.number = number

    def __str__(self):
        return f"Row {self.row}, seat {self.number}"

print(Seat("F", 12))
```

Output:

```
Row F, seat 12
```

## Try it

`main.py` has an `Item` class like the one you wrote in "Defining a class: __init__ and self". Give it a `__str__` method that returns the item as a bill line, the quantity, the name, then the cost in dollars with two decimal places:

```
2 x Pizza: $37.00
```

The starter prints two items. Press **Run**, then **Check**. The check also tries its own items. Press **Reset** to go back to the starting file.

## Hint

`__str__` must `return` the text, not print it. The cost is in cents: `self.cost / 100`, with `:.2f`.

## Check

The check makes its own `Item`s (including a cost under a dollar, a quantity of 10, and a cost of 0) and `str()` of each must be the exact line. No message shows a right value.
