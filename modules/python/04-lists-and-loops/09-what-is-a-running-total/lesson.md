+++
key = "what-is-a-running-total"
work_area = "answer"

[check]
type = "answer"
expected = "50"
match = "number"
hint = "each pass takes that pass's amount off what was left after the pass before."
+++
# What a running total is

## Concept

A **running total** is a value you build up across a loop, one pass at a time.

It needs two things:

- a **starting value**, set once, **before** the loop;
- a step in the loop body that works out the new value from the **old value** and the current item, such as "add this number to the total".

After the last pass, it holds the result for the whole row. If it were set back to its starting value at the start of every pass, each pass would throw away what the passes before had built up.

## Example

In plain English:

1. Start with `pile = 0`.
2. For each coin 20, 50 and 10: `pile = pile + coin`.

After the first pass `pile` is 20, after the second 70, and after the third **80**.

## Try it

Predict the result. Work through this program:

1. Start with `left = 100`.
2. For each amount 30, 15 and 5: `left = left - amount`.

What is `left` at the end? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 50: 100 − 30 = 70, then 70 − 15 = 55, then 55 − 5 = 50. `70` is the slip of taking off only the first amount, and `95` of starting again from 100 on every pass.
