+++
key = "combining-conditions"
work_area = "answer"

[check]
type = "answer"
expected = "false"
match = "case_insensitive"
hint = "with \"and\", both parts must be true."
+++
# Combining conditions

## Concept

Sometimes one yes-or-no question isn't enough. You can join two conditions into one, with three joining words:

- **and** is true only when **both** parts are true. If either part is false, the whole thing is false.
- **or** is true when **at least one** part is true, including when both are. It's false only when both parts are false.
- **not** goes in front of one condition and flips it: not true is false, and not false is true.

Work out each part on its own first, then join the answers.

## Example

A museum lets you in free if you're under 5 **or** over 75. Ada is 80.

- "Ada is under 5" is false.
- "Ada is over 75" is true.
- false **or** true gives **true**: Ada gets in free.

If the rule used **and** instead, false **and** true would give false. No one can be both under 5 and over 75, so no one would get in free.

## Try it

Predict the result. A ride at the show needs you to be at least 120 cm tall **and** at least 8 years old. Mia is 125 cm tall and 7 years old.

Is "Mia is at least 120 cm tall and at least 8 years old" true or false?

Type `true` or `false` in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `false` (any capitals): Mia is tall enough, but not old enough, and "and" needs both.
