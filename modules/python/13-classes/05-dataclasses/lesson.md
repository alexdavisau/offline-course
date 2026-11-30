+++
key = "dataclasses"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Less typing: dataclasses

## Concept

Many classes mostly hold data, and their `__init__` just copies each parameter into an attribute. The standard library's `dataclasses` module writes that for you.

Put `@dataclass` (a **decorator**: a line starting with `@` that changes what follows) on the line above the class, and list each attribute with its type:

```python
@dataclass
class Point:
    x: int
    y: int = 0
```

From that, Python writes:

- an `__init__` taking the attributes in order, so `Point(3)` works, with `y` defaulting to 0;
- a readable print-out, `Point(x=3, y=0)`;
- `==` that compares the attributes, so two points with the same values are equal.

You can still add your own methods below the attributes.

## Example

```python
from dataclasses import dataclass

@dataclass
class Book:
    title: str
    pages: int
    read: bool = False

    def long(self):
        return self.pages > 400

b = Book("Dune", 612)
print(b, b.long(), b == Book("Dune", 612))
```

Output:

```
Book(title='Dune', pages=612, read=False) True True
```

## Try it

In `main.py`, define a dataclass `Order` with the attributes `person` (a `str`), `item` (a `str`), `cents` (an `int`) and `qty` (an `int`, defaulting to 1), in that order. Give it one method, `cost(self)`, that gives back the price times the quantity.

The starter makes two orders. Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

`from dataclasses import dataclass` at the top. The default goes after the type: `qty: int = 1`. Attributes with defaults must come after those without.

## Check

`Order` must be a dataclass with exactly the fields `person`, `item`, `cents` and `qty` in that order, `qty` defaulting to 1, and `cost()` must give back the right whole number for the check's own orders. No message shows a right value.
