+++
key = "with-open"
work_area = "editor"
editable = ["main.py", "visits.txt"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Closing files for you: with

## Concept

It's easy to forget `.close()`, and if the program stops with an error before it gets there, the file is never closed. A `with` block closes the file for you:

```python
with open(name, encoding="utf-8") as f:
    text = f.read()
```

The file is open for the indented lines and closed as soon as the block ends, even if one of them fails. `as f` names the file object.

A `for` loop over the file object gives one line at a time, each still ending in its newline. That's handy for a big file, because it never holds the whole file at once. `.strip()` (from **Tidying text: strip and replace**) takes the newline off.

## Example

```python
total = 0
with open("rainfall.txt", encoding="utf-8") as f:
    for line in f:
        total = total + int(line.strip())
print(f"{total} mm")
```

If `rainfall.txt` holds the lines `12`, `0` and `31`, it prints `43 mm`.

## Try it

Your lesson folder has `visits.txt`: one place name per line, for each visit someone made this week.

`main.py` starts with `filename = "visits.txt"`. Below it, use a `with` block and a `for` loop over the file to make `places`, a list of the lines with their newlines and end spaces stripped, in order. Then make `count`, how many visits there were (a whole number).

Press **Run**, then **Check**. The check also tries other files. Press **Reset** to go back to the starting files.

## Hint

Start with `places = []` before the `with`, and `append` each stripped line inside the loop.

## Check

The check runs `main.py` with `filename` pointing at other files (one visit, lines with spaces at their ends, and a last line with no newline), and `places` and `count` must match each one. The file must be opened with a `with` block. No message shows a right value.
