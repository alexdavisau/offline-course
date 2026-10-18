+++
key = "replace"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "[server]\nhost = example.com\nport = 9090\n"
+++
# Replacing characters with r and R

## Concept

`r` followed by a character replaces the one character under the cursor. You stay in Normal mode, so it's the quickest way to fix a one-letter typo.

`R` switches to **Replace mode**. In Replace mode, each character you type overwrites the one under the cursor, instead of pushing the rest of the line along as Insert mode does. `Esc` goes back to Normal mode. While you're in Replace mode, Neovim shows `-- REPLACE --` at the bottom of the screen.

## Example

| Line, and where the cursor is | You press | The line afterwards |
|---|---|---|
| `the bog barked`, on the `b` of `bog` | `rd` | `the dog barked` |
| `year: 1999`, on the `1` | `R`, type `2026`, `Esc` | `year: 2026` |

## Try it

In `practice.txt`, fix the typo in `hpst` with `r`, and overwrite the port number `8080` with `9090` using `R`. Save and quit with `:wq`.

Press **Check** when Neovim has closed. Press **Reset** to start again.

## Hint

Made a mistake? Press `Esc`, then `u` to undo it.

## Check

`practice.txt` must read `[server]`, `host = example.com` and `port = 9090`. Any keys that get it there pass.
