+++
key = "delete-lines"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbread\ntea\n"
+++
# Deleting lines

## Concept

Pressing an operator twice makes it act on the whole line the cursor is on. So `dd` deletes the current line, wherever the cursor is on it, and the lines below move up to fill the gap.

It's the quickest way to delete one line: `dj` would take the line below as well.

## Example

A file holds three colours, and the cursor is on line 1:

```
red
green
blue
```

You press `j` to move to `green`, then `dd`. The file becomes:

```
red
blue
```

## Try it

Delete the `eggs` line from `practice.txt`. Move to it, delete it with `dd`, then save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

**Want more practice?** `:Tutor` lesson 2 is all about deleting. Leave it with `:q!`, then press **Reopen**.

## Hint

If you deleted the wrong line, press `:q!` and `Enter` to quit without saving, then **Reopen** and try again.

## Check

`practice.txt` must be unchanged apart from the `eggs` line being gone.
