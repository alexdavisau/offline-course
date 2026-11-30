+++
key = "shift-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "packing:\n  clothes:\n    shirts\n    socks\n    jumper\n  bathroom:\n    toothbrush\n    soap\n"
+++
# Indenting lines: > and <

## Concept

`>>` shifts the cursor's line one step to the right, and `<<` shifts it one step to the left. `>` and `<` are operators, like `d`, so they take a count or a motion: `3>>` shifts three lines, `>j` shifts this line and the next, and `>` in Visual mode shifts the selected lines.

How far is "one step"? Two settings decide it:

- `:set shiftwidth=2` makes each step 2 columns;
- `:set expandtab` makes the step out of spaces rather than a Tab character.

Neovim's own step is 8 columns, made with a Tab, so set both first. Settings last until you quit; they aren't saved in the file.

`.` repeats a shift, so `>>` then `.` shifts a line two steps.

## Example

With `:set shiftwidth=2 expandtab`, and the cursor on the first of three lines `a`, `b` and `c`:

| You press | The file afterwards |
|---|---|
| `>>` | `  a`, `b`, `c` |
| `j`, `Vj`, `>` | `  a`, `  b`, `  c` |
| `.` | `  a`, `    b`, `    c` |

## Try it

`practice.txt` is a packing list with no indenting. Indent it into an outline: the two headings `clothes:` and `bathroom:` one step (2 spaces) in, and the things under them two steps (4 spaces) in, so the file reads:

```
packing:
  clothes:
    shirts
    socks
    jumper
  bathroom:
    toothbrush
    soap
```

Type `:set shiftwidth=2 expandtab` first. Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

Shift everything below `packing:` one step first (`j`, `V`, `G`, `>`), then the items one more step each: `3>>` on `shirts` does all three.

## Check

`practice.txt` must be the eight lines above, indented with spaces (spaces at the end of a line are ignored). A Tab character in place of the spaces fails: if you see wide gaps, `:set expandtab` was missed, and `u` takes the shift back. The check sees only the saved file, so `I` and typed spaces also pass.
