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

To find customer 7's orders, SQLite with no help has to read **every** row of `orders` and keep the ones that match. With 124 rows that takes no time; with ten million it does.

An **index** is a second, sorted list kept alongside a table: the values of one column (or a few), each with a pointer to its row. Like the index at the back of a book, it lets SQLite jump straight to the rows with `customer_id = 7` instead of reading from the first page to the last.

What an index helps:

- `WHERE` conditions on the indexed column: `= 7`, `> '2026-03-14'`, `BETWEEN`;
- joins on that column, since a join looks rows up by key;
- `ORDER BY` that column, since the list is already sorted.

What it costs: space, and time on every `INSERT`, `UPDATE` and `DELETE`, because the index has to be kept up to date too. So you add indexes for the questions that are asked often, not for every column.

A table's `INTEGER PRIMARY KEY` already works like an index: looking up `order_id = 40` is fast without one.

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
