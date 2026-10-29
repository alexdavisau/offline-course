+++
key = "save-and-quit"
work_area = "neovim"
needs_setup = "get-set-up"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "hello world\n"
+++
# Typing, saving and quitting

## Concept

The Neovim panel has `practice.txt` open. (On a phone or tablet, it's under the Work tab.) The block on the first letter is the **cursor**. It marks where you are in the file.

Commands that start with `:` are typed at the bottom of the screen. Press `:` in Normal mode, type the command, then press `Enter`.

- `:w` writes (saves) the file.
- `:q` quits Neovim.
- `:wq` does both: saves, then quits.
- `:q!` quits **without** saving and throws your changes away. It's handy when you've made a mess.

Insert mode puts the text you type **just before** the cursor.

## Example

A file holds the line `there`, with the cursor on the `t`. You press:

`i` · type `Hi ` (with a space at the end) · `Esc` · `:wq` · `Enter`

Before:

```
there
```

After:

```
Hi there
```

Neovim saves the file and closes.

## Try it

`practice.txt` holds the word `world`. Make it read `hello world`. Use Insert mode to type, then press `Esc` and save and quit with `:wq`.

When Neovim has closed, press **Check**. If something goes wrong, press **Reset** to get the starting file back and open Neovim again.

## Hint

If letters you typed turned into commands instead, you weren't in Insert mode. Quit without saving with `:q!`, press **Reopen**, and start again with `i`.

## Check

`practice.txt` must read `hello world`.
