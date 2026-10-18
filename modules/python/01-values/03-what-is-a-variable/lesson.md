+++
key = "what-is-a-variable"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "work out the right-hand side first, then store it."
+++
# What a variable is

## Concept

A **variable** is a name that holds a value, like a labelled box. You put a value in the box, and later you use the name to get the value back.

Programs write this with `=`:

```
x = 3
```

Read `=` as "store", not "equals". This line means "store 3 in the box called `x`".

A box holds one value at a time. Storing a new value replaces the old one.

The right-hand side of `=` is always worked out first, and then the result is stored. So `n = n + 1` makes sense: take what's in `n`, add 1, and put the result back in `n`.

## Example

```
apples = 4
apples = apples + 6
```

Line 1 stores 4 in `apples`. On line 2, the right-hand side is worked out first: `apples + 6` is 4 + 6 = 10. Then 10 is stored in `apples`, replacing the 4.

At the end, `apples` holds **10**.

## Try it

Predict the result. After these two lines run, what number is in `x`?

```
x = 3
x = x + 2
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5.
