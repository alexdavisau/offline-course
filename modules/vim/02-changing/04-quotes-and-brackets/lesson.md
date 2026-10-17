+++
key = "quotes-and-brackets"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "[window]\ntitle = \"Notes\"\nsize = [1024, 768]\ncolour = \"blue\"\n"
+++
# Quotes and brackets

## Concept

Text in quotes or brackets has its own text objects. The second key is the quote or bracket itself:

| Keys | Covers |
|---|---|
| `i"` and `a"` | text in double quotes |
| `i'` and `a'` | text in single quotes |
| `i(` and `a(` | text in round brackets |
| `i[` and `a[` | text in square brackets |
| `i{` and `a{` | text in curly brackets |

As with words, `i` is inner (only the text between the pair) and `a` is around (the text and the pair itself). Put the cursor anywhere between the pair, or on one of them. They work with `d` and `c`, like every text object.

## Example

The line `print("hi there")`, with the cursor on the `h` of `hi`:

| You press | The line afterwards |
|---|---|
| `ci"`, type `bye`, `Esc` | `print("bye")` |
| `da(` (on the same starting line) | `print` |

## Try it

Make `practice.txt` read:

```
[window]
title = "Notes"
size = [1024, 768]
colour = "blue"
```

- Change the title between the quotes with `ci"`.
- Replace `(800, 600)`, brackets and all, with `[1024, 768]`: use `ca(` and type the new value with its square brackets.
- Delete the note `(was red)`, brackets and all, with `da(`. The space left at the end of the line doesn't matter.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

`ci(` keeps the round brackets and changes only what's inside them. To swap the brackets too, use `a`.

## Check

`practice.txt` must read the four lines above. Spaces at the end of a line are ignored.
