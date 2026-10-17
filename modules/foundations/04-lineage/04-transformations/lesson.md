+++
key = "transformations"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "after grouping there is one row per group."
+++
# Each arrow does something

## Concept

Each arrow on a lineage map stands for a step that changes the data. Four kinds of step cover most of them:

| Step | What it does to the rows |
|---|---|
| **Filter** | keeps only some rows: fewer rows |
| **Join** | adds columns from another table, and maybe rows |
| **Calculate** | adds a new column worked out from others |
| **Aggregate** | groups rows and adds them up: fewer rows, one per group |

Reading the step tells you whether the grain, what one row means, has changed.

## Example

A bike-hire scheme's step `trips -> trips_by_day` groups a week of 1,200 trips by day and counts them. That's an aggregate. The output has one row per day: **7** rows.

## Try it

A sample of 40 café orders was placed over five days, Monday to Friday. The step `orders_clean -> daily_totals` groups the orders by day and adds up their totals.

How many rows does `daily_totals` have? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 5 (also accepted: five, 5 rows): one per day. 40 (treated as a copy), 8 (40 ÷ 5), 1 and 7 fail.
