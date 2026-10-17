+++
key = "len"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Counting items

## Concept

`len(guests)` gives the number of items in the list `guests`, as a whole number. An empty list has a length of `0`.

Because positions start at 0, the last item is always at position `len(guests) - 1`, one less than the length. Working it out from `len` means the code still finds the last item when the list grows or shrinks.

## Example

```python
queue = ["Ana", "Ben", "Cal"]
print(len(queue))
print(queue[len(queue) - 1])
```

Output:

```
3
Cal
```

Copy it into `main.py` and press **Run** to see it for yourself.

## Try it

`main.py` sets `guests`, a list of names. Below it, make two variables:

- `count`: how many guests there are;
- `last`: the last guest in the list.

Work both out from the list, so they stay right if guests are added or removed. Press **Run**, then try adding a name to the list and press **Run** again. Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If you get *IndexError: list index out of range*, the position is one too big: the last item is at `len(guests) - 1`.

## Check

The check runs `main.py` with `guests` swapped for lists of 1, 3 and 6 names, and the starter's five. Each time, `count` must be the number of names (an int) and `last` the last name. Typed-in values pass the starter's list but fail the others.
