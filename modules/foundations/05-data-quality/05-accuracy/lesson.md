+++
key = "accuracy"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(accuracy|inaccuracy|inaccurate|not\s+accurate)(\s+(dimension|problem|issue|rule|failure))?'''
match = "regex"
hint = "the form is fine. Compare the value with the receipt."
+++
# Accuracy

## Concept

**Accuracy** asks: does the value match the real world, or a trusted source of truth?

A value can pass every validity rule and still be wrong. So accuracy is usually checked by **comparing** with something you trust more: a receipt, a form, a count made by hand.

## Example

At a gym, a member's phone number is stored as ten digits starting with 04, exactly the right form. But one digit is wrong, and texts go to a stranger. It's **valid** but **inaccurate**.

## Try it

Suppose order 7004's `total` were stored as $18.00 in the café's `orders` table, while the till receipt for that order says $21.00, and the receipt is right. The stored total is positive and well formed.

Which dimension has failed: validity or accuracy? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be accuracy (also accepted: inaccuracy, inaccurate, the accuracy dimension, an accuracy problem, it's accuracy, it is inaccurate). Validity fails.
