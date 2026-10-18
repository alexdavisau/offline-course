+++
key = "orphans"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [11, 25],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Consistency: rows that point at nothing

## Concept

**Consistency** asks: do the tables fit together? Part of it is that every foreign key points at a row that exists. A loan for member 99, when there's no member 99, is an **orphan**.

To find orphans, keep every row of the child table with `LEFT JOIN`, then keep the ones whose parent side is empty. It's the query from **Finding what has no match**, starting from the table that holds the foreign key:

```sql
SELECT l.loan_id, l.member_id
FROM loans AS l
LEFT JOIN members AS m
  ON m.member_id = l.member_id
WHERE m.member_id IS NULL;
```

Some foreign keys may be empty on purpose: a loan with no member might be a book out on display. A NULL key points at nothing by design, so a rule on a key like that also needs `AND l.member_id IS NOT NULL`.

## Example

Orders whose customer doesn't exist. Walk-in orders have no `customer_id` on purpose, so they're left out:

```sql
SELECT o.order_id, o.customer_id
FROM orders AS o
LEFT JOIN customers AS c
  ON c.customer_id = o.customer_id
WHERE c.customer_id IS NULL
  AND o.customer_id IS NOT NULL;
```

It returns no rows, so the rule passes. Without the last line, it would return the 12 walk-in order lines.

## Try it

In `query.sql`, show the `address_id` and `customer_id` of every address whose customer doesn't exist in `customers`.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

An inner join drops the very rows you're looking for: keep every address with `LEFT JOIN`, then test the customer's side. (`NOT IN` or `NOT EXISTS` with a subquery pass too, but `LEFT JOIN` is the way this course teaches.)

## Check

The query's rows must be one row, address 11 with customer 25, in either column order. `c.customer_id IS NULL`, `c.name IS NULL`, any aliases, and `NOT IN` or `NOT EXISTS` with a subquery pass. Mistakes: an inner join (0 rows), `LEFT JOIN` with no `WHERE` (15 rows), and testing the address's side, `a.customer_id IS NULL` (0 rows).
