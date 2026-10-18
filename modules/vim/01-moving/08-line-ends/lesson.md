+++
key = "line-ends"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "to do\nbuy milk\ncall mum\n"
+++
# Jumping along a line

## Concept

Three motions jump to a point on the current line:

| Key | Moves to |
|---|---|
| `0` (zero) | the very start of the line |
| `^` | the first character that isn't a space |
| `$` | the end of the line |

Like every motion, they work with `d`. `d$` deletes from the cursor to the end of the line, and `d0` deletes from the start of the line up to the cursor.

## Example

The line `    apples and pears` starts with four spaces:

| You press | Result |
|---|---|
| `0` | cursor on the first space |
| `^` | cursor on the `a` of `apples` |
| `$` | cursor on the final `s` |

With the cursor on the `a` of `and`, `d$` leaves `    apples ` and `d0` leaves `and pears`.

## Try it

Line 2 of `practice.txt` reads `TODO: buy milk`. Make it read `buy milk`. Put the cursor on the `b` of `buy`, then delete back to the start of the line with `d0`. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

`w` treats the `:` as a word of its own, so it takes two presses of `w` to get from `TODO` to `buy`.

## Check

Line 2 must read `buy milk`, and the other lines must not change.
