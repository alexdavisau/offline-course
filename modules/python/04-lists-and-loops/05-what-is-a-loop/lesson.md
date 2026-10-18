+++
key = "what-is-a-loop"
work_area = "answer"

[check]
type = "answer"
expected = "7"
match = "number"
hint = "the steps say take away 1 on every pass, whatever the number is."
+++
# What a loop is

## Concept

A **loop** repeats the same steps once for each item in a row of items. Each repeat is called a **pass**.

The steps are the same on every pass. What changes is the item: on each pass, the steps work on the next item in the row. When the items run out, the loop ends and the program carries on with whatever comes after it.

So a loop over 4 items makes 4 passes, and a loop over no items makes none.

## Example

In plain English:

1. Start with `k = 0`.
2. For each of the numbers 8, 2, 6 and 1: add 1 to `k`.

There are four numbers, so there are four passes. Each pass adds 1, whatever the number is: `k` goes 1, 2, 3, 4. At the end, `k` is **4**.

## Try it

Predict the result. Work through this program:

1. Start with `n = 10`.
2. For each of the numbers 3, 4 and 5: take 1 away from `n`.

What is `n` at the end? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 7: three passes, each taking away 1. `-2` is the slip of taking away the numbers themselves.
