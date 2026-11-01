+++
key = "word-objects"
work_area = "neovim"
needs_setup = "get-set-up"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "notes\nI really like this\nwe meet on Tuesday\npack the hat\n"
+++
# Inner and around a word

## Concept

There are two text objects for a word:

| Keys | Covers |
|---|---|
| `iw` | the word only |
| `aw` | the word and the space after it |

`diw` deletes just the word, so the spaces either side are left next to each other. `daw` takes one space away with the word, so the line closes up neatly. When the word is the last on its line, there's no space after it, so `aw` takes the space before it instead.

## Example

The line `a big red bus`, with the cursor on the `e` of `red`:

| You press | The line afterwards |
|---|---|
| `diw` | `a big  bus` (two spaces left together) |
| `daw` (on the same starting line) | `a big bus` |

And at the end of a line: in `the bus bus`, with the cursor on the last `bus`, `daw` leaves `the bus`.

## Try it

Three lines of `practice.txt` have a word doubled up. Delete one copy of each with `daw`, so that the lines read `I really like this`, `we meet on Tuesday` and `pack the hat`. Put the cursor anywhere in the word first. Then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

If two spaces are left between words, that was `diw`. `daw` takes a space away with the word.

## Check

Lines 2 to 4 must read `I really like this`, `we meet on Tuesday` and `pack the hat`, and line 1 must not change. Spaces at the end of a line are ignored, so `dw` on the last `hat` passes too.
