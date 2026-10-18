+++
key = "scalar-subquery"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# A subquery that gives one value

## Concept

A subquery that returns one row with one column gives a single value. It's called a **scalar subquery**, and it can stand anywhere a number can: in a `WHERE`, or as a column in the `SELECT` list.

```sql
SELECT name, minutes,
  minutes - (
    SELECT AVG(minutes)
    FROM classes
  ) AS above_average
FROM classes;
```

Each class shows how far it runs over (or under) the average.

Why not `WHERE minutes > AVG(minutes)`? A `WHERE` looks at one row at a time, and an average needs all the rows, so SQLite refuses with "misuse of aggregate". Giving the average its own query in brackets solves it.

Make sure the subquery gives one value. If it returns several rows, SQLite quietly uses the first.

## Example

The order lines with a bigger quantity than the average order line:

```sql
SELECT COUNT(*) AS big_lines
FROM orders
WHERE quantity > (
  SELECT AVG(quantity) FROM orders
);
```

Press **Run** to try queries like this one. Output:

```
big_lines
---------
       55
```

## Try it

In `query.sql`, show the `name` and `price` of every menu item that costs more than the average price of all the items. Work the average out inside the query, rather than typing it in.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

`WHERE price > AVG(price)` fails, because the average needs all the rows and the `WHERE` sees one at a time. Give the average its own query, in brackets: `(SELECT AVG(price) FROM items)`.

## Check

The check script grades the whole file as one query. Its rows must be the five items dearer than the average price (Iced coffee 7.0, Ham and cheese croissant 8.5, Avocado toast 16.0, Bacon and egg roll 12.5 and Almond croissant 7.0), in any row order and either column order. The query text must hold a subquery, `(SELECT`: `price > (SELECT AVG(price) FROM items)`, `>=` (no price equals the average), a CTE or a join to a derived table that works the average out, any keyword case and a missing `;` pass. Mistakes: a typed-in average (`price > 6.55`) fails with "work the average out in the query"; `WHERE price > AVG(price)` fails with SQLite's "misuse of aggregate" error (sqlcheck adds its HAVING note; the Hint says the average needs its own query); a subquery over one category, such as food only, fails on the rows.
