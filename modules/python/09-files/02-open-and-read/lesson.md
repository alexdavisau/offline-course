+++
key = "open-and-read"
work_area = "editor"
editable = ["main.py", "notes.txt"]

[check]
type = "python"
script = "check.py"
timeout_secs = 15

[run]
python = "main.py"
+++
# Opening and reading a file

## Concept

`open(name, encoding="utf-8")` opens a file for reading and gives back a **file object**. `name` is a path; a plain name means a file in the current folder. Always give the encoding (see **Characters and bytes: encodings**), or a computer set up for another language may garble the accents.

- `.read()` on the file object gives the whole file as one piece of text.
- `.close()` finishes with the file. Every file you open should be closed.

Each line in the text ends with a newline character, `\n`. `text.splitlines()` cuts the text into a list of lines, with the newlines removed.

A name that isn't there stops the program with `FileNotFoundError`.

## Example

```python
f = open("poem.txt", encoding="utf-8")
text = f.read()
f.close()
lines = text.splitlines()
print(len(lines), "lines; the last is:", lines[-1])
```

If `poem.txt` holds three lines ending with `The end.`, it prints `3 lines; the last is: The end.`

## Try it

Your lesson folder has a file, `notes.txt`, holding a short to-do list, one item per line:

```
Buy milk
Call the plumber
Return library books
Book the car service
```

`main.py` starts with `filename = "notes.txt"`. Below it, open that file (use `filename`, not the name typed again), read it, close it, and make:

1. `count`: how many lines it has (a whole number);
2. `first`: its first line, as text, with no newline on the end.

Press **Run**, then **Check**. The check also tries other files. Press **Reset** to go back to the starting files.

## Hint

`text.splitlines()` gives the lines without their newlines, so `len()` counts them and `[0]` is the first.

## Check

The check runs `main.py` with `filename` pointing at other files (one line, a line with an accented letter, and six lines), and `count` and `first` must match each one (`count` as a whole number, `first` without its newline). `open` must be given `encoding="utf-8"`. No message shows a right value.
