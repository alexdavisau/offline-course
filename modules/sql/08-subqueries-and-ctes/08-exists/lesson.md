+++
key = "exists"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Is there a match? EXISTS and NOT EXISTS

## Concept

`EXISTS (subquery)` asks "is there at least one matching row?". `NOT EXISTS` flips it. Tie the subquery to the outer row, as in **What a correlated subquery is**. What it selects doesn't matter, so `SELECT 1` is usual:

```sql
SELECT m.name
FROM members AS m
WHERE NOT EXISTS (
  SELECT 1 FROM loans AS l
  WHERE l.member_id = m.member_id AND l.overdue = 1
);
```

These are the members with no overdue loan, including members with no loans at all.

Why not `member_id NOT IN (SELECT member_id FROM loans WHERE overdue = 1)`? Say one overdue loan has a NULL `member_id`. `NOT IN` must check that a member differs from every value in the list, and against NULL the answer is unknown, as in **Missing values and dates**. Unknown is never true, so `NOT IN` returns no rows at all. `NOT EXISTS` never meets the NULL.

## Example

The customers who have a work address:

```sql
SELECT c.customer_id, c.name
FROM customers AS c
WHERE EXISTS (
  SELECT 1 FROM addresses AS a
  WHERE a.customer_id = c.customer_id AND a.kind = 'work'
);
```

Press **Run** to try queries like this one. Output:

```
customer_id      name
-----------  ------------
          1  Mia Thompson
         10  Sam Lee
```

## Try it

In `query.sql`, show the `customer_id` and `name` of every customer who has **never** paid cash, including any customer who has never ordered at all.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Use `NOT EXISTS`, with the cash test inside the subquery, tied to each customer by `customer_id`. If you get no rows from `NOT IN`, that's the NULL trap: one cash order is a walk-in. A `LEFT JOIN` with `IS NULL`, from **Finding what has no match**, also works, with the cash test in its `ON`.

## Check

The check script grades the whole file as one query. Its rows must be the six customers with no cash order (5 Jack O'Brien, 7 Lucas Rossi, 9 Noah Williams, 10 Sam Lee, 13 Zara Ali and 20 Tom Davies, who has never ordered), in any row order and either column order. Any correct query passes: `NOT EXISTS`, `LEFT JOIN orders AS o ON o.customer_id = c.customer_id AND o.paid_by = 'cash'` with `WHERE o.order_id IS NULL`, and `NOT IN` with `customer_id IS NOT NULL` inside its subquery. Mistakes: a bare `NOT IN` (0 rows: the walk-in's NULL makes it unknown for everyone), `NOT EXISTS` not tied to the customer (0 rows), and an inner join that leaves out Tom Davies (5 rows) all get the too-few nudge, which names the NULL trap, the tie and the customers who never ordered; "paid by card at least once" (19 rows) gets the too-many nudge.
