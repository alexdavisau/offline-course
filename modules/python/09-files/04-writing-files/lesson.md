+++
key = "writing-files"
work_area = "editor"
editable = ["main.py"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Writing a file

## Concept

Give `open` a second argument, the **mode**, to write instead of read:

- `"w"` (write) creates the file, or **empties** it first if it's already there.
- `"a"` (append) adds to the end of the file, creating it if needed.

`f.write(text)` writes text to the file. Unlike `print`, it doesn't add a newline: put `\n` on the end of each line yourself. It only takes text, so turn a number into text first, with an f-string or `str()`.

As with reading, use a `with` block, so the file is closed, and everything written is saved, when the block ends.

## Example

```python
scores = [18, 25, 9]
with open("scores.txt", "w", encoding="utf-8") as f:
    for s in scores:
        f.write(f"{s} points\n")
print("Saved")
```

It prints `Saved`, and `scores.txt` holds three lines: `18 points`, `25 points` and `9 points`.

## Try it

`main.py` starts with `outname = "shopping.txt"` and `items`, a list of things to buy. Below them, write a file named by `outname` with one line per item, each starting with a dash and a space: `- bread`. Then print `Wrote 3 items` (with the right number).

**Run** prints only that one line; the list goes into `shopping.txt`. Press **Check** to have it read back. The check also tries other lists. Press **Reset** to go back to the starting file.

## Hint

Each `write` needs its own `\n`, or the items all end up on one line.

## Check

The check runs `main.py` with `outname` pointing at a new file and other lists in place of `items` (one item, five items, and an empty list), then reads the file back: it must hold exactly one `- item` line per item, each ending in a newline, and nothing else. Run must print `Wrote N items`.
