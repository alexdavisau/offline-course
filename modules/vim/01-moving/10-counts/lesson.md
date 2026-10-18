+++
key = "counts"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "line one\nline two\nline three\nline seven\nline eight\n"
+++
# Counts

## Concept

Type a number before a motion and Vim repeats it that many times. `3j` moves down three lines, and `5w` moves forward five words.

A number before an operator works too. `2dd` deletes two lines, starting with the one the cursor is on.

## Example

A file of five lines, with the cursor on line 1:

```
keep
keep
drop
drop
keep
```

`2j` moves down two lines to the first `drop`. `2dd` deletes both `drop` lines, leaving three `keep` lines.

## Try it

Delete the three lines of `practice.txt` that start with `remove`, all at once. From the top, move to the first of them with a count, then delete all three with a single count and `dd`. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

Line 4 is three lines below line 1.

## Check

The three `remove` lines must be gone, and the other five lines must be unchanged.
