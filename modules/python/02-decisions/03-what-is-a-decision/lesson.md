+++
key = "what-is-a-decision"
work_area = "answer"

[check]
type = "answer"
expected = "24"
match = "number"
hint = "8 is not more than 10, so the program takes the \"otherwise\" step."
+++
# What a decision is

## Concept

So far, every program has run all of its steps, from the top down. A **decision** lets a program choose which steps to run.

A decision has a **condition**: a yes-or-no question, usually a comparison. If the condition is true, the program takes one path. If it's false, it takes another path, or simply skips the step. Either way, it then carries on with the steps after the decision.

A decision can have more than two paths. Then the program asks the questions in order, from the top, and takes the **first** path whose answer is true. It ignores the rest, even if their answers are true too. So the order of the questions matters.

## Example

A tiny program, in plain English:

1. Start with the number 30.
2. If the number is more than 20, take away 10.
   Otherwise, add 5.
3. Double it.

30 is more than 20, so step 2 takes away 10: 30 − 10 = 20. The "otherwise" step is skipped. Then 20 doubled = **40**.

Start with 12 instead, and 12 is not more than 20, so step 2 adds 5: 12 + 5 = 17. Then 17 doubled = **34**.

## Try it

Predict the result. Work through this program from the top:

1. Start with the number 8.
2. If the number is more than 10, halve it.
   Otherwise, add 4.
3. Double it.

Type the number you end up with in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 24: 8 is not more than 10, so add 4 to get 12, then double it.
