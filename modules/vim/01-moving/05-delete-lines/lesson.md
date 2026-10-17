+++
revision = 2
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "shopping list\nmilk\nbread\ntea\n"
+++
# Deleting lines

## Concept

In Neovim, type an operator and then a motion, both in Normal mode. Nothing appears at the bottom while `d` waits for its motion. That's normal: just press the motion key next.

`dd` deletes the current line, and the lines below move up to fill the gap.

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

Press **Check** when Neovim has closed. Press Reset to start again.

**Want more practice?** `:Tutor` lesson 2 is all about deleting. Leave it with `:q!`, then press Reopen.

## Hint

If you deleted the wrong line, press `:q!` and `Enter` to quit without saving, then Reopen and try again.

## Check

`practice.txt` must be unchanged apart from the `eggs` line being gone.
