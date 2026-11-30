+++
key = "jump-list"
work_area = "neovim"
editable = ["practice.txt"]

[check]
type = "file_equals"
file = "practice.txt"
expected = "INVOICE FINAL\nitem: chairs 4\nitem: tables 2\nitem: cups 50\nitem: urn 1\nitem: lights 6\nitem: rug 1\nitem: fan 2\nTotal items: 10\nitem: bins 3\nitem: signs 5\nnotes: paid in cash\n"
+++
# Going back: the jump list

## Concept

Some moves are **jumps**: they can take the cursor far away in one go. `G`, `gg`, a `/` search, `n`, `*`, a mark such as `'a`, and `%` (next lesson) are jumps; `j`, `w` and `f` are not.

Vim remembers where each jump started, in the **jump list**, so you can retrace your steps:

- `Ctrl-o` goes back to where you were before the last jump (o for *older*);
- `Ctrl-i` goes forward again (the `Tab` key does the same).

Press `Ctrl-o` more than once to go further back, one jump at a time. It's like the back button in a web browser, and it saves setting a mark when you didn't know you'd want to come back.

## Example

A file of 50 lines, with the cursor on line 10:

| You press | Where the cursor goes |
|---|---|
| `/sale` then `Enter` | line 31, the next `sale` |
| `G` | line 50 |
| `Ctrl-o` | back to line 31 |
| `Ctrl-o` | back to line 10 |
| `Ctrl-i` | forward to line 31 |

## Try it

`practice.txt` is an invoice with three things left to do, far apart. Do them in this order, using `Ctrl-o` to come back:

1. `/Total` to jump to the total, and replace its `?` with the number of `item` lines, `10`.
2. `G` to jump to the last line, and finish it: `notes: paid in cash`.
3. `Ctrl-o` twice to get back to line 1, and change `DRAFT` to `FINAL`.

Save and quit with `:wq`, then press **Check**. Press **Reset** to start again.

## Hint

The first `Ctrl-o` takes you back to the total, where you were before `G`; the second goes back to where you were before the search: line 1. In some terminals `Ctrl-o` does nothing until you press `Esc` to leave Insert mode.

## Check

`practice.txt` must read with `INVOICE FINAL` on line 1, `Total items: 10` and `notes: paid in cash` at the end, and every `item` line unchanged (spaces at the end of a line are ignored). The check sees only the saved file, so `gg` in place of `Ctrl-o` also passes: the jump list is there for when the way back isn't one key.
