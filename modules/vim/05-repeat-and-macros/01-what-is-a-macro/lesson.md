+++
key = "what-is-a-macro"
work_area = "answer"
[check]
type = "answer"
expected = "2"
match = "number"
hint = "recording runs the keys as well as saving them, so line 1 gets its ! while you record. The j at the end moves down a line, and @a plays the keys once more, on line 2."
+++
# What a macro is

## Concept

`.` repeats one change. A **macro** repeats a whole run of keys: moves, changes, searches, anything you can type in Normal mode.

You **record** it once. `q` followed by a letter, say `qa`, starts recording into register `a`, and the bottom line shows `recording @a`. Every key you press from then on is saved, **and** does its job as normal. `q` again stops the recording.

Then `@a` **plays** the keys back, exactly as you typed them, from wherever the cursor is.

The trick is to end the recording where the next run should start: a macro that finishes with `j` leaves the cursor on the next line, ready to play again.

## Example

A file of three lines, `a`, `b` and `c`, with the cursor on line 1:

| You press | What happens |
|---|---|
| `qa` | recording into register `a` starts |
| `A`, type `.`, `Esc`, `j` | line 1 becomes `a.`, and the cursor moves to line 2 |
| `q` | recording stops |
| `@a` | line 2 becomes `b.`, and the cursor moves to line 3 |

## Try it

Predict the result. A file has four lines: `one`, `two`, `three` and `four`, and the cursor is on line 1. You press:

`qa`, then `A`, type `!`, `Esc`, `j`, then `q`, then `@a`.

How many lines end with `!` now?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): recording changes line 1, and `@a` changes line 2. 1 (forgetting that recording also runs the keys), 3 and 4 fail, with the hint line.
