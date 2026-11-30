+++
key = "format-specs"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Widths and decimals in f-strings: format specs

## Concept

Inside an f-string's braces, a colon starts a **format spec**: how to show the value. The pieces go in this order:

- the alignment: `<` left, `>` right, `^` centred;
- the width, a whole number;
- for a decimal, `.2f`: exactly two digits after the point, rounded.

So `{price:>8.2f}` shows `price` right-aligned in 8 characters, with two decimal places, and `{name:<12}` shows `name` left-aligned in 12. Numbers right-align by default and text left-aligns, but writing the `<` or `>` makes the layout clear to whoever reads the code next.

## Example

```python
def stop(place, km):
    return f"{place:<10}{km:>7.1f}"

print(stop("Dubbo", 391.5))
print(stop("Ceduna", 1265.04))
```

Output:

```
Dubbo       391.5
Ceduna     1265.0
```

Both lines are 17 characters, so the numbers line up at the right. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` prints three rows of a receipt, using a function `row(name, cents)` that isn't written yet. Define it above the prints. It must **return** one line of text:

- the name, left-aligned in a width of 12;
- then the price in dollars (the cents divided by 100), right-aligned in a width of 8, with two decimal places.

For the starter, **Run** should print:

```
Pizza          18.50
Tap water       0.00
Banquet      1234.56
```

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Two pairs of braces in one f-string, side by side, with nothing between them: `f"{name:<12}{...}"`.

## Check

`row` must take two parameters. The check calls it with other names and prices (`("Tea", 5)`, `("Lamington", 1005)` and `("Water", 0)` among them) and each line must be exact: 20 characters, the name padded to 12, the price in dollars with two decimal places, right-aligned in 8. It must return the line, not print it. A wrong line shows what was given back, never the right one.
