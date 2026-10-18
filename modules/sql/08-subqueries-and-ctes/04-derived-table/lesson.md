+++
key = "derived-table"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# A table you make with a subquery

## Concept

A subquery can also stand in `FROM`. Its result is a table you made for this one query, called a **derived table**, and the outer query reads it like any other table.

Give it a name with `AS`, so the outer query can name its columns:

```sql
SELECT AVG(t.people) AS avg_class
FROM (
  SELECT class_id,
    COUNT(*) AS people
  FROM bookings
  GROUP BY class_id
) AS t;
```

The inner query counts the people booked into each class: one row per class. The outer query then averages those counts. One query can't do both, because an aggregate can't hold another aggregate: `AVG(COUNT(*))` is an error.

SQLite would run it without the name `t`, but many databases insist on one, and `t.people` says where the column comes from.

## Example

The most order lines on any one day:

```sql
SELECT MAX(t.lines) AS busiest_day
FROM (
  SELECT date(ordered_at) AS day,
    COUNT(*) AS lines
  FROM orders
  GROUP BY date(ordered_at)
) AS t;
```

Press **Run** to try queries like this one. Output:

```
busiest_day
-----------
         10
```

The inner query gives 14 rows, one per day, with 7 to 10 lines each. The outer query picks the biggest.

## Try it

In `query.sql`, show one number: the average number of order lines per loyalty-card customer, counting only customers who have ordered. Round it to one decimal place.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Count each customer's order lines in the derived table, one row per customer, and average those counts outside it. Walk-in orders have no `customer_id`: if you group them too, they become one big customer with no name.

## Check

The check script grades the whole file as one query. It must return one row holding 5.9 (112 order lines over 19 customers, 5.894…, rounded to one decimal place). `ROUND(AVG(t.n), 1)` over a derived table that groups by `customer_id` with `WHERE customer_id IS NOT NULL`, the same with an inner join to `customers`, any name for the derived table (or none), and the form with no derived table, `ROUND(1.0 * COUNT(customer_id) / COUNT(DISTINCT customer_id), 1)`, pass. A typed-in number fails, `FROM` or not: the check runs the query again with every second row of every table deleted, where the answer becomes 3.2, and a right answer that doesn't change fails with "count from the data". Each typical mistake has its own nudge, and no message prints the answer: walk-ins kept as a group of their own (6.2), whole-number division (5), dividing by all 20 customers (5.6), no rounding (5.894736842105263) and rounding to a whole number (6). No outer query (19 rows, one per customer) fails on the row count.
