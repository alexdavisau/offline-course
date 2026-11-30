+++
key = "buffers-windows-tabs"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = ":q closes a window, the view, not the file behind it. Count the files Neovim has loaded: one at the start, one more from :e."
+++
# Buffers, windows and tabs

## Concept

Neovim keeps three things apart:

- A **buffer** is a file loaded into memory: the text you're editing. Opening a file makes a buffer, and it stays loaded until you quit Neovim, even when you can't see it.
- A **window** is a view onto a buffer. The screen can be split into several windows, and two windows can show the same buffer: an edit in one shows in the other.
- A **tab** is a layout of windows. Most people need only one.

So closing a window (`:q` with more than one window open) only takes away a view. The buffer is still there, and `:ls` still lists it, ready to show again.

`:ls` lists the buffers, each with a number. `%a` marks the one in the window you're in, and `h` marks a **hidden** one: loaded, but in no window.

## Example

You start Neovim with `nvim list.txt`, then:

| You type | Windows | Buffers (`:ls`) |
|---|---|---|
| (at the start) | 1, showing `list.txt` | 1: `list.txt` |
| `:sp` | 2, both showing `list.txt` | still 1 |
| `:e notes.txt` (in one of them) | 2: `notes.txt` and `list.txt` | 2 |

## Try it

Predict the result. You start Neovim with `nvim notes.txt`. You type `:sp` to split the window, then `:e todo.txt` in the new window, then `:q` to close that window.

How many buffers does `:ls` list now?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): `notes.txt` and `todo.txt`, which is hidden now that its window has closed. 1 (as if closing the window closed the file) and 3 fail, with the hint line.
