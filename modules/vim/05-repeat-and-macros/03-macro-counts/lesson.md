+++
key = "macro-counts"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "kai: 34 years\nlena: 29 years\nmax: 41 years\nnell: 8 years\nori: 63 years\npip: 12 years\nquinn: 55 years\nrosa: 17 years\nsol: 70 years\ntam: 26 years\n"
+++
# Playing it again: @@ and counts

## Concept

After `@a`, `@@` plays the **same** macro again, whichever register it was. It's quicker to type, and you don't need to remember the letter.

A count plays a macro that many times in a row: `9@a` is `@a` nine times. A macro that ends on the next line can finish a long list in one go.

If a run of the macro fails part-way, say an `f` finds nothing, the rest of the count stops there. That's a safety net: the last line of the file ends the run instead of going wrong.

## Example

A file of six lines like `red 1`, and a macro in register `a` that changes one line and ends with `j`, recorded on line 1:

| You press | Lines changed |
|---|---|
| `@a` | line 2 |
| `@@` | line 3 |
| `3@a` | lines 4, 5 and 6 |

## Try it

`practice.txt` has ten lines like `kai 34`. Turn each into `kai: 34 years`. Record a macro on line 1, then play it on the other nine with **one** count, so the file reads:

```
kai: 34 years
lena: 29 years
max: 41 years
nell: 8 years
ori: 63 years
pip: 12 years
quinn: 55 years
rosa: 17 years
sol: 70 years
tam: 26 years
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

The names are different lengths, so find the space with `f` and a space, rather than counting with `l`. Then `i` for the colon, `A` for ` years`, and `j` to finish.

## Check

`practice.txt` must be the ten lines above (spaces at the end of a line are ignored). The check sees only the saved file, so `@a` nine times, `@@`, or typing also pass: the count is there to do all nine at once.
