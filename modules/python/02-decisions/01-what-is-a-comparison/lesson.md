+++
key = "what-is-a-comparison"
work_area = "answer"

[check]
type = "answer"
expected = "false"
match = "case_insensitive"
hint = "\"more than 10\" leaves out 10 itself."
+++
# What a comparison gives

## Concept

A **comparison** asks a yes-or-no question about two values: is this one bigger, smaller, or the same as that one? The answer is always one of two values, **true** or **false**.

The common comparisons are:

- **more than** and **less than**
- **at least** (more than, or the same) and **at most** (less than, or the same)
- **the same as** and **not the same as**

Watch the edges. "More than 10" is false for 10 itself, but "at least 10" is true for 10. Mixing these two up is the most common slip with comparisons.

## Example

A shop gives free shipping on orders of **at least** $40.

```
order is 55:   55 is at least 40     gives true
order is 40:   40 is at least 40     gives true    (the same counts)
order is 39:   39 is at least 40     gives false
```

If the rule were **more than** $40 instead, the $40 order would give false.

## Try it

Predict the result. A café gives a free coffee to anyone with **more than** 10 stamps on their card. Sam has exactly 10 stamps.

Is "Sam's stamps are more than 10" true or false?

Type `true` or `false` in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `false` (any capitals): 10 is not more than 10.
