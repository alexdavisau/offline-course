+++
key = "hjkl"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbrown bread\ntea\n"
+++
# Moving with h, j, k and l

## Concept

In Normal mode, four keys move the cursor one step:

| Key | Moves |
|---|---|
| `h` | left |
| `j` | down |
| `k` | up |
| `l` | right |

They sit under your right hand on the middle row of the keyboard, so you don't have to reach for the arrow keys. The arrow keys work too, but `h j k l` are worth learning: later commands build on them.

## Example

A file holds three lines, and the cursor is on the first letter of line 1:

```
one
two
three
```

You press `j` `j` to move down to `three`, then `i`, type `number `, `Esc`, `:wq`, `Enter`. The file becomes:

```
one
two
number three
```

## Try it

Make line 3 of `practice.txt` read `brown bread`. Move there with `j`, type the new word in Insert mode, then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

**Want more practice?** Neovim has a built-in tutorial. Type `:Tutor` and press `Enter`, then work through lesson 1. It replaces `practice.txt` on screen, so when you're done type `:q!` and press `Enter`, then press **Reopen** to come back here.

## Hint

If `j` typed a *j* into the file, you're in Insert mode. Press `Esc` first.

## Check

Line 3 must read `brown bread`, and the other lines must not change.
