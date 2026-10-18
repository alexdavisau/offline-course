+++
key = "file-ends"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "red\ngreen\nblue\n"
+++
# Jumping to the top and bottom

## Concept

Two motions jump through the whole file at once:

- `gg` goes to the first line.
- `G` (a capital G, so hold `Shift`) goes to the last line.

In a long file they save a lot of `j` and `k` presses.

## Example

A file of notes, with the cursor somewhere in the middle:

```
title
note one
note two
the end
```

`G` then `dd` deletes `the end`. Then `gg` jumps to `title`.

## Try it

Delete the first line and the last line of `practice.txt`, so only the three colours are left. Use `gg` and `G` to get to them and `dd` to delete them. Then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Check

Only the three colour lines `red`, `green` and `blue` must be left.
