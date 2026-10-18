+++
key = "customer-spend"
work_area = "editor"
editable = ["spend.sql"]
project = true
builds_on = ["aliases", "group-by", "what-is-a-key", "inner-join", "table-aliases", "join-three-tables", "left-join", "missing-matches", "what-is-fan-out", "count-distinct", "join-on-the-key"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: spend per customer"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: customers who never ordered"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: members per suburb (home addresses)"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < spend.sql"]
+++
# Project: the customer spend report

## Concept

This is the chapter's project. There's no new idea in it: you'll join, group and count, all together.

The sales pack had no dollar figures, because the prices are in `items` and the orders are in `orders`. Joins fix that. The owner now wants to know who spends what, who has never ordered, and where the members live, without counting anyone twice.

`spend.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

## Example

One step of the pattern, on different data: the units paid for in cash, per category.

```sql
SELECT i.category,
  SUM(o.quantity) AS cash_units
FROM orders AS o
JOIN items AS i
  ON o.item_id = i.item_id
WHERE o.paid_by = 'cash'
GROUP BY i.category;
```

**Run** shows each query, then its result:

```
 category    cash_units
-----------  ----------
coffee               16
cold drinks           1
food                 12
tea                   3
```

## Try it

Answer the three questions in `spend.sql`, one query each:

1. **Spend per customer:** one row per customer who has ordered, with `name` and `spend`: the total of `quantity * price` over their order lines, in dollars as SQLite gives it (a number such as 12.5; no rounding needed).
2. **Customers who never ordered:** the `customer_id` and `name` of every customer with no order at all.
3. **Members per suburb:** for each suburb that has a `home` address, `suburb` and `members`: how many different customers have a home address there (a whole number). Count only customers who exist in `customers`.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

If a suburb's number looks too high, count customers, not address rows.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `spend.sql`, runs it on the café data and compares the rows in any order. Typed-in rows fail, `FROM` or not: the check runs each query again with every second row of every table deleted, and a right answer that doesn't change fails with "query the data, don't type the rows in". Capitals, spacing, a missing `;`, any table aliases, `JOIN` or `INNER JOIN`, either side of each `=` first and the order of the columns don't matter. The column names must be the ones the question gives.

- **question 1: spend per customer:** 19 rows, one per customer who ordered, named `name` and `spend` (Sam Lee 82.0 is customer 3, 54.5 is customer 10). `GROUP BY c.customer_id` with or without `c.name`, and `SUM(i.price * o.quantity)`, pass. Grouping by name (18 rows), joining `addresses` too (totals of customers 1, 10, 12 and 14 doubled, or only 10 rows with an inner join), not multiplying by price, and keeping walk-ins (a row with no name) fail.
- **question 2: customers who never ordered:** one row, customer 20, Tom Davies. `NOT EXISTS` passes, and so does `NOT IN` once the walk-ins' NULL `customer_id` values are left out of its list (with them in, `NOT IN` returns no rows and fails, correctly). An inner join or `= NULL` (no rows), no `WHERE` (113 rows) and `IS NOT NULL` (19 rows) fail.
- **question 3: members per suburb (home addresses):** 5 rows (Camperdown 1, Enmore 1, Glebe 3, Marrickville 2, Newtown 2), named `suburb` and `members`. `COUNT(DISTINCT a.customer_id)` after the join passes. `COUNT(*)` (Marrickville 3: customer 12's home address is stored twice), no join to `customers` (adds Burwood, the address with no customer), no `kind` filter (9 rows) and the customer's own suburb instead of the address's fail.

It draws on: Naming columns with AS, Grouping with GROUP BY, What a key is, Joining two tables, Short names for tables, Joining three tables, Keeping every row with LEFT JOIN, Finding what has no match, Why joins can multiply rows, Spotting fan-out with COUNT(DISTINCT), and Join on keys, not names.
