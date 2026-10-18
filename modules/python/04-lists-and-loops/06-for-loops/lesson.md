+++
key = "for-loops"
work_area = "editor"
editable = ["main.py"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\""]
timeout_secs = 15

[run]
cmd = ["python3", "main.py"]
+++
# Looping over a list

## Concept

Python writes a loop over a list with `for`:

```python
for card in deck:
    print(card)
```

- The first line is `for`, a name of your choice, `in`, the list, and a colon `:`.
- The steps to repeat are the **body**: the indented lines under it, just like the block under an `if`.
- On each pass, the name (`card` here) holds the current item: the first item on the first pass, the second on the next, and so on.

The first line after the body that isn't indented runs once, after the loop has finished.

## Example

```python
pets = ["cat", "dog"]
for pet in pets:
    print(f"I like {pet}")
print("Done")
```

Output:

```
I like cat
I like dog
Done
```

Copy it into `main.py` and press **Run** to see it for yourself. Then add a third pet to the list and press **Run** again.

## Try it

`main.py` sets `tools`. Write a `for` loop that prints `Tool: ` and then the tool's name, one line for each tool. After the loop, print `Done` once.

For the starter's list, **Run** must print:

```
Tool: saw
Tool: drill
Tool: hammer
Tool: level
Done
```

Then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If `Done` prints after every tool, its `print` is indented, so it's part of the body. Take the spaces off so it lines up with `for`.

## Check

The check runs `main.py` with `tools` swapped for lists of 1, 2, 4 and 5 tools. Each time it must print one `Tool: <name>` line per tool, in order, then `Done`. The file must use a `for` loop.
