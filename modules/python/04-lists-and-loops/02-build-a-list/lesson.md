+++
key = "build-a-list"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Building a list

## Concept

Python writes a list between square brackets, `[` and `]`, with a comma between the items. Text items need quotes, as always, and numbers don't. `[]`, with nothing inside, is an **empty list**: the place to start when you'll add the items later.

To add an item, use the list's `append` method: `basket.append("tea")` puts `"tea"` on the **end** of `basket`, so the list grows by one.

The text methods give back a new value. `append` is different: it changes the list itself and gives nothing back. So write it on a line of its own. `basket = basket.append("tea")` would throw the list away and leave `basket` holding `None`, Python's value for "nothing".

## Example

```python
colours = ["red", "green"]
colours.append("blue")
print(colours)
empty = []
print(empty)
```

Output:

```
['red', 'green', 'blue']
[]
```

Python shows text in single quotes when it prints a list. Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

Follow the three comments in `main.py`:

1. Make `days`, a list of the text `Mon`, `Tue` and `Wed`, in that order.
2. Make `basket`, an empty list.
3. Add `"bread"` and then `"milk"` to the end of `basket`, using `append` once for each.

Press **Run**: it should print `['Mon', 'Tue', 'Wed']` and then `['bread', 'milk']`. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If Python says *NameError: name 'Mon' is not defined*, the item needs quotes: `"Mon"`. If `basket` prints `None`, the `append` line has `basket =` in front of it: take that off.

## Check

`days` must be the list `['Mon', 'Tue', 'Wed']` and `basket` the list `['bread', 'milk']`. `basket` must start empty and get both items from `basket.append(...)`: the check runs the file again with `basket` starting as `[]` and expects the same two items. Single or double quotes, spaces and a trailing comma are all fine; round brackets (a tuple) are not.
