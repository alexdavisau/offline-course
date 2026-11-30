+++
key = "insert-select"
work_area = "editor"
editable = ["script.sql"]

[check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[run]
sql = "script.sql"
seed = "../../_data/cafe.sql"
+++
# Filling a table from a query

## Concept

`INSERT` can take its rows from a `SELECT` instead of from `VALUES`. Put the query where `VALUES` would go, and each row the query returns becomes a new row in the table:

```sql
INSERT INTO busy_classes (class_id, name)
SELECT class_id, name
FROM classes
WHERE bookings >= 20;
```

The query's columns fill the listed columns in order, first to first, so their names don't need to match. Any query works here: joins, `GROUP BY`, CTEs, everything from earlier chapters.

This is how a new table is loaded from the data you already have, and it stays right however many rows there are: nobody has to type them in.

## Example

A table for the food menu, filled from `items`:

```sql
CREATE TABLE food_menu (
  name  TEXT,
  price REAL
);
INSERT INTO food_menu (name, price)
SELECT name, price
FROM items
WHERE category = 'food' AND price < 7;
SELECT * FROM food_menu;
```

Press **Run** to try statements like these. Output:

```
       name         price
------------------  -----
Nan's banana bread    6.5
Blueberry muffin      5.0
```

## Try it

`script.sql` already makes a table called `regulars`. Below it, fill `regulars` with one row for each customer who has **7 or more** order lines, using `INSERT … SELECT`:

- `customer_id` and `name` from `customers`;
- `order_lines`: how many order lines that customer has (a whole number).

Add a `SELECT` from `regulars` at the end to see what went in, press **Run**, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Write the `SELECT` on its own first, the way **Grouping with GROUP BY** and **Filtering groups with HAVING** did, and **Run** it. When its rows look right, put `INSERT INTO regulars (customer_id, name, order_lines)` above it.

## Check

The check runs the whole file on a fresh copy of the café data, then reads `regulars`: it must hold exactly the six customers with 7 or more order lines (3 Sam Lee 7, 4 Aisha Rahman 10, 6 Priya Natarajan 7, 10 Sam Lee 7, 12 Ethan Brown 10, 17 Isla Chen 8). Then it runs the file again with one more order line for customer 19 (Hana Sato, who has 6), and she must appear with 7: rows typed in with `VALUES` fail there with "fill regulars from the orders". A join with `GROUP BY` and `HAVING`, a CTE, a correlated subquery for the count, `COUNT(o.order_id)` and grouping by `c.customer_id` or by both columns all pass. Mistakes: `> 7` (only three rows; the line says 7 itself counts), counting order lines from the whole table (one row), grouping by `name` only (the two Sam Lees merge, and the key clashes or the count is wrong), `SUM(quantity)` in place of a count (wrong figures), and deleting the `CREATE TABLE` (no such table).
