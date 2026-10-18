+++
key = "grain"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "one row per line on the order, however many of that item the line is for."
+++
# Grain: what one row means

## Concept

The **grain** of a table is what exactly one row stands for.

Two tables can both be about sales and still have different grain. One might have one row per order. Another might have one row per line on an order: one item and how many of it.

So before you count or add anything up, ask: **one row per what?** The answer tells you what a count of rows means.

## Example

A bike-hire scheme has two tables:

- `trips` has **one row per trip**. A rider who hires a bike twice in a day has two rows that day.
- `daily_riders` has **one row per rider per day**. The same rider, on the same day, has one row.

Counting rows in `trips` counts trips. Counting rows in `daily_riders` counts riders on each day. Same people, different grain.

## Try it

The café keeps the lines of each order in a table called `order_items`. One row is one line on an order: an item and its quantity.

Order 7004 is for 2 lattes and 1 blueberry muffin.

How many rows does order 7004 have in `order_items`?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Write the order out as lines, the way a docket shows it. How many lines are there?

## Check

The answer must be the number 2: one line for the lattes and one for the muffin. 3 (counting each item) and 1 (counting the order) fail.
