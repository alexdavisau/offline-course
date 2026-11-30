+++
key = "what-is-a-register"
work_area = "answer"

[check]
type = "answer"
expected = '''["'`]?twoone\s*["'`]?'''
match = "regex"
hint = "dw took one and the space after it, and that text is now in the register. $ moves to the last letter of the line, and p puts the register's text just after the cursor."
+++
# What a register is

## Concept

Vim calls copying **yanking**, with `y`, and pasting **putting**, with `p`. Between the two, the text waits in a **register**: a named slot that holds a piece of text. Most of the time you use the **unnamed register**, the one `y` fills and `p` reads unless you name another.

Here's the surprise: `d` and `c` fill the unnamed register too. Every delete keeps a copy of what it took, so `d` is really "cut". Delete a line, move somewhere else, press `p`, and the line comes back there.

It also means the register holds only your **latest** yank or delete. Yank a word, then delete something else, and `p` puts the deleted text, not the yanked word.

## Example

The line `sun and rain`, with the cursor on the `s` of `sun`:

| You press | The line afterwards | The register holds |
|---|---|---|
| `dw` | `and rain` | `sun ` (with its space) |
| `$` then `p` | `and rainsun ` | still `sun ` |

## Try it

Predict the result. The line reads `one two`, and the cursor is on the `o` of `one`. You press `dw`, then `$`, then `p`. What does the line read now?

Type the line in the answer box (a space at the end doesn't matter), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `twoone`, with or without the space that follows it (`dw` takes `one ` into the register, leaving `two`; `$` goes to its last letter; `p` puts `one ` after it, giving `twoone `). Quotes around it are fine. `two one` (as if `p` added a space first) and `one two` (as if nothing had moved) fail, with the hint line.
