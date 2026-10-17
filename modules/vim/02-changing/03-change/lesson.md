+++
key = "change"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "pet: dog\ncolour: green\nsize: small\n"
+++
# Changing text with c

## Concept

`c` (for *change*) is an operator, like `d`. It deletes what the motion or text object covers, then switches to Insert mode so you can type what goes in its place. Press `Esc` when you've finished typing.

| You press | Changes |
|---|---|
| `ciw` | the word the cursor is on |
| `c$` | from the cursor to the end of the line |
| `C` | the same as `c$`, just as `D` is the same as `d$` |
| `cc` | the whole line, just as `dd` deletes it |

One surprise: `cw` doesn't take the space after the word, though `dw` does. Vim treats `cw` as "change to the end of this word", because you nearly always want to type a new word in its place. So with the cursor at the start of a word, `cw` and `ciw` do the same thing.

## Example

The line `the cat sat down`, with the cursor on the `c` of `cat`:

| You press | The line afterwards |
|---|---|
| `cw`, type `dog`, `Esc` | `the dog sat down` |
| `w` `C`, type `ran away`, `Esc` | `the dog ran away` |

## Try it

Make `practice.txt` read:

```
pet: dog
colour: green
size: small
```

Change `cat` and `red` with `ciw` (or `cw`). On line 3, put the cursor on the `l` of `large` and use `C` to replace the rest of the line. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

Keys typed after `c` go into the file until you press `Esc`. If letters turned up where you didn't want them, quit without saving with `:q!`, press **Reopen** and try again.

## Check

`practice.txt` must read `pet: dog`, `colour: green` and `size: small`. Any keys that get it there pass.
