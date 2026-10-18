+++
key = "words"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "morning notes\nthe quick brown jumps over the lazy dog\nthis line stays as it is\n"
+++
# Moving by word

## Concept

Three motions move a word at a time:

| Key | Moves to |
|---|---|
| `w` | the start of the next word |
| `b` | back to the start of the previous word |
| `e` | the end of the current word |

They're motions, so `d` works with them. `dw` deletes from the cursor to the start of the next word: the word and the space after it.

## Example

The line `the big red bus`, with the cursor on the `t` of `the`:

| You press | Result |
|---|---|
| `w` `w` | cursor on the `r` of `red` |
| `dw` | `the big bus` (`red ` deleted) |
| `b` | cursor back on the `b` of `big` |

## Try it

On line 2 of `practice.txt`, delete the word `fox` and the space after it, using `dw`. Get there with `j` and `w`, then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

`dw` deletes from wherever the cursor is. Make sure it's on the `f` of `fox` first, not in the middle of the word.

## Check

Line 2 must read `the quick brown jumps over the lazy dog`, and the other lines must not change.
