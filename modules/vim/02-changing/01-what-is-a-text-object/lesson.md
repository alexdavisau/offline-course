+++
key = "what-is-a-text-object"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a text object takes the whole word, however far into it the cursor is."
+++
# Text objects

## Concept

So far an operator has always acted on a motion. `dw` deletes from the cursor to wherever `w` lands, so where the cursor starts matters: from the middle of a word, `dw` deletes only the end of it.

A **text object** is the other thing an operator can act on. It doesn't say "from here to there". It names a whole piece of text that the cursor is somewhere inside: a word, the text between two quotes, or the text in a pair of brackets. The operator acts on all of it, wherever in it the cursor is.

A text object is two keys, typed straight after the operator:

1. `i` for **inner** (just the thing itself), or `a` for **around** (the thing plus what surrounds it, such as a space, or the quotes or brackets).
2. A key for the kind of thing. `w` means a word.

So `diw` reads "delete inner word": delete the word the cursor is on, all of it.

Text objects only work after an operator. On its own in Normal mode, `i` still switches to Insert mode.

## Example

The line `the weekend is here`, with the cursor on the `k` of `weekend`:

| You press | The line afterwards |
|---|---|
| `dw` | `the weeis here`: only `kend ` goes, from the cursor to the next word |
| `diw` (on the same starting line) | `the  is here`: all of `weekend` goes, and the spaces either side stay |

## Try it

Predict the result. The line reads `strawberry jam`, and the cursor is on the `b` of `strawberry`. You press `diw`. How many letters are left on the line? Spaces don't count.

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: all of `strawberry` goes, leaving ` jam`. (`dw` would have left `strawjam`, which has 8 letters.)
