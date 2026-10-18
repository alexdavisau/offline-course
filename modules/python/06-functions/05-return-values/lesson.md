+++
key = "return-values"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Giving back a result: return

## Concept

`return` followed by a value ends the function and hands that value back to the caller:

```python
def area(width, height):
    return width * height
```

The call is then replaced by the value, so you can use it anywhere a value goes: store it (`room = area(3, 4)`), add to it, or print it.

`return` ends the function straight away. Any lines after it in the body don't run. An `if` inside the body can have a `return` in each branch, so the function gives back one value or another.

A function that only prints gives back `None` (see **Showing a value or giving it back**), so its result can't be used in a sum.

## Example

```python
def area(width, height):
    return width * height

floor = area(5, 4)
print(floor)
print(area(2, 3) + floor)
```

Output:

```
20
26
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` prints `line_cost(1850, 2)`, but `line_cost` isn't defined yet. Above the `print`, define `line_cost` with two parameters, `price` (in cents) and then `quantity`. It must **return** the cost of that many items, in cents, a whole number. It doesn't print anything itself.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If **Run** shows `None`, the function works the cost out but doesn't hand it back: end it with `return` and the cost, rather than printing it.

## Check

`line_cost` must be defined with two parameters. The check calls it with `(1850, 2)`, `(425, 4)` and `(0, 3)`, and it must give back each cost in cents as a whole number (`int`), without printing anything itself. A function that prints the cost and gives back `None` fails with "line_cost printed a value but gave back None: use return". A wrong sum (such as `price + quantity`) fails with "gave back the wrong number", and the right value is never shown.
