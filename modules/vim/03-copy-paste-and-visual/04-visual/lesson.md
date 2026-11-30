+++
key = "visual"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "Meet on Friday at the park.\nBring a hat and some water.\n"
+++
# Selecting text with v

## Concept

So far an operator comes first, then what it acts on: `d` then `w`. **Visual mode** turns that round. You select the text first, and see it highlighted, then press the operator.

`v` starts Visual mode at the cursor. Every motion you know now stretches the selection: `w`, `e`, `$`, `f`, `t`, and counts too. When the highlight covers exactly what you want, press:

- `d` to delete it,
- `y` to yank it, or
- `c` to change it (type the new text, then `Esc`).

`Esc` leaves Visual mode without doing anything. The bottom line shows `-- VISUAL --` while you're in it.

Seeing the selection first helps with an odd-shaped piece of text, where it's hard to know which motion fits.

## Example

The line `It was very, very cold.`, with the cursor on the `v` of the first `very`:

| You press | What happens |
|---|---|
| `v` | Visual mode starts on the `v` |
| `f ` then `f ` (`f` and a space, twice) | the highlight covers `very, very ` |
| `d` | it's deleted: `It was cold.` |

## Try it

`practice.txt` has two lines that say too much. Use `v`, a motion, and `d` to cut them down so the file reads:

```
Meet on Friday at the park.
Bring a hat and some water.
```

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Start the selection on the first character you want gone (a comma or a space), stretch it to the last, and check the highlight before pressing `d`. `;` repeats the last `f`, inside Visual mode too.

## Check

`practice.txt` must be the two lines above (spaces at the end of a line are ignored). The check sees only the saved file, so any keys that get it there pass, `dt` and `df` included: Visual mode is there so you can see what you're about to delete.
