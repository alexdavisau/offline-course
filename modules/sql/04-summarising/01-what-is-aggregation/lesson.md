+++
key = "what-is-aggregation"
work_area = "answer"

[check]
type = "answer"
expected = "21"
match = "number"
hint = "the WHERE keeps the rows first. Then add up only those."
+++
# What aggregation is

## Concept

Until now, every query gave back one result row for each table row it kept. Many questions are about the rows **together**: how many orders were there? What did they add up to?

An **aggregate function** turns many rows into one value. Two examples:

- `COUNT(*)` counts the rows;
- `SUM(column)` adds up a column.

The `WHERE` still runs first. It keeps the rows that pass, and only those are counted or added.

A query whose `SELECT` list holds only aggregates returns a **single row**, however many rows went into it.

## Example

A made-up table called `sales`:

| day | cups |
|---|---|
| Mon | 12 |
| Tue | 9 |
| Wed | 15 |
| Thu | 9 |

`SELECT COUNT(*), SUM(cups) FROM sales;` gives one row:

| COUNT(*) | SUM(cups) |
|---|---|
| 4 | 45 |

Four rows went in; 12 + 9 + 15 + 9 = 45.

## Try it

Predict the result. Here's a table called `stalls`:

| name | sold |
|---|---|
| a | 4 |
| b | 7 |
| c | 0 |
| d | 10 |
| e | 3 |

What number does `SELECT SUM(sold) FROM stalls WHERE sold >= 4;` show?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 21: the rows with 4, 7 and 10 pass the `WHERE`. 24 is the likely mistake, from adding every row.
