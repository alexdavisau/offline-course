+++
key = "what-is-while"
work_area = "answer"

[check]
type = "answer"
expected = "32"
match = "number"
hint = "the question is asked before every pass: 16 is still less than 20, so there's one more pass."
+++
# What a while loop is

## Concept

A loop over a list knows how many passes it will make: one per item. A **while loop** doesn't. It repeats its steps for as long as a **condition** is true.

Before every pass, it asks the condition. If it's true, the steps run, and then the question is asked again. As soon as it's false, the loop ends and the program carries on after it. If it's false the very first time, there are no passes at all.

So the steps must change something the condition looks at. If nothing changes, the condition stays true and the loop never ends: an **infinite loop**.

## Example

In plain English:

1. Start with `k = 10`.
2. While `k` is more than 0: take 4 away from `k`.

- 10 is more than 0, so `k` becomes 6.
- 6 is more than 0, so `k` becomes 2.
- 2 is more than 0, so `k` becomes −2.
- −2 is not more than 0, so the loop ends.

Three passes, and `k` ends at **−2**.

## Try it

Predict the result. Work through this program:

1. Start with `n = 1`.
2. While `n` is less than 20: double `n`.

What is `n` when the loop ends? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 32: `n` goes 1, 2, 4, 8, 16, and 16 is still less than 20, so it doubles once more to 32. `16` is the slip of stopping one pass early.
