+++
key = "defining-methods"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Methods: functions that belong to a class

## Concept

A function defined inside a class is a **method**. Like `__init__`, its first parameter is `self`, the object it was called on, so it can read and change that object's attributes.

You call it with a dot, and Python passes the object as `self`: `counter.bump(2)` runs `bump(self=counter, by=2)`. That's how `"hi".upper()` and `scores.append(7)` work too.

A method can change the object (`self.count = self.count + by`), give back a value worked out from it (`return self.count * 2`), or both. Each object's methods work on that object only.

## Example

```python
class Jar:
    def __init__(self):
        self.coins = []

    def drop(self, cents):
        self.coins.append(cents)

    def worth(self):
        return sum(self.coins)

jar = Jar()
jar.drop(200)
jar.drop(50)
print(jar.worth(), len(jar.coins))
```

Output:

```
250 2
```

## Try it

`main.py` has the start of a class `Tab`, for a café tab: `__init__` takes the customer's name and starts an empty list, `lines`. Add three methods:

1. `add(self, item, cents)`: puts the pair `(item, cents)` on the end of `lines`;
2. `total(self)`: gives back the cents of all the lines added up, a whole number (0 for an empty tab);
3. `dearest(self)`: gives back the **name** of the dearest item, or `None` for an empty tab.

The starter uses them. Press **Run**, then **Check**. The check also tries its own tabs. Press **Reset** to go back to the starting file.

## Hint

Loop over `self.lines`: each line is a tuple, so `for item, cents in self.lines:` unpacks it.

## Check

The check makes its own `Tab`s (an empty one, one with a single item, and one with five, the dearest not first or last) and calls the methods. Two tabs at once must keep separate lines. No message shows a right value.
