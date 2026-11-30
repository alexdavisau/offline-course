+++
key = "what-is-an-index"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "an index on customer_id helps a query that looks rows up by customer_id. Statement 1 doesn't touch orders, and statement 3 has to read every order whatever the order."
+++
# What an index is

## Concept

To find customer 7's orders, SQLite with no help reads **every** row of `orders`. With 124 rows that takes no time; with ten million it does.

An **index** is a sorted list kept alongside a table: the values of a column, each pointing to its row. It lets SQLite jump straight to `customer_id = 7`.

It helps:

- `WHERE` on the indexed column: `= 7`, `> '2026-03-14'`, `BETWEEN`;
- joins on that column;
- `ORDER BY` that column, as the list is already sorted.

It costs space, and time on every `INSERT`, `UPDATE` and `DELETE`, which must keep it up to date. So index the questions asked often, not every column.

A table's `INTEGER PRIMARY KEY` already works like one: `order_id = 40` is fast without an index.

## Example

A book's index, the same idea on paper: to find every page about "mulch" you check the index under M, then turn to pages 12 and 87, rather than reading all 300 pages.

## Try it

Predict the result. The café adds an index on `orders (customer_id)`. Which one of these statements can it make faster?

1. `SELECT COUNT(*) FROM items;`
2. `SELECT * FROM orders WHERE customer_id = 7;`
3. `SELECT SUM(quantity) FROM orders;`

Type the statement's number (1, 2 or 3) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): it looks rows up by `customer_id`. 1 (a different table) and 3 (every row is needed anyway) fail, with the hint line.
