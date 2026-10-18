+++
key = "uniqueness"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "count the ids that repeat, not the rows they sit on."
+++
# Uniqueness

## Concept

**Uniqueness** asks: does something that should appear once appear only once?

A primary key with repeats is the classic failure. It also does damage beyond itself: a repeated key makes a join match twice, so totals fan out (see **Fan-out: when a join repeats rows**).

Here, count a uniqueness problem as the number of **values that repeat**, not every row involved. (Another common count is the surplus rows, the copies beyond the first; in this lesson the two agree.)

## Example

A library's member numbers: 1, 2, 3, 3, 4.

One value, 3, appears more than once. That's **1** repeated member number, on 2 rows.

## Try it

Suppose a café table that should hold each customer once had these `customer_id` values:

```
11, 12, 13, 12, 14, 15, 15, 16
```

How many different ids appear more than once? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (also accepted: two, 2 ids): 12 and 15. 4 (the rows involved), 1, 6 and 8 fail.
