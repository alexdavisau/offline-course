+++
key = "what-is-an-expression"
work_area = "answer"

[check]
type = "answer"
expected = "21"
match = "number"
hint = "the new column is price times 3 for that row. The stored price doesn't change."
+++
# What an expression is

## Concept

So far every column in a result came straight from a table. A query can also **work something out**.

An **expression** is a small calculation written in a query, such as `price * 2`. Put one in the `SELECT` list and the database works it out for every row, one row at a time, using that row's values. The answer shows in a new column of the result.

The table itself is never changed. The new column exists only in the result, and the original columns still hold their old values.

## Example

A made-up table called `parcels`:

| label | kg |
|---|---|
| A | 2 |
| B | 5 |
| C | 8 |

`SELECT label, kg * 1000 FROM parcels;` shows each weight in grams:

| label | kg * 1000 |
|---|---|
| A | 2000 |
| B | 5000 |
| C | 8000 |

Row A has `kg` 2, so its new column is 2 × 1000 = 2000. The `kg` column in `parcels` still holds 2, 5 and 8.

## Try it

Predict the result. Here's a table called `tickets`:

| kind | price |
|---|---|
| Adult | 12 |
| Child | 7 |
| Senior | 9 |
| Family | 30 |

The query is `SELECT kind, price * 3 FROM tickets;`. What number appears in the new column on the Child row?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 21: the Child price, 7, times 3. 7 is the likely mistake, from reading the stored price instead of the new column.
