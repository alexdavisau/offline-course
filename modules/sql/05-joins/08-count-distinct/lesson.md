+++
key = "count-distinct"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Spotting fan-out with COUNT(DISTINCT)

## Concept

`DISTINCT`, from **Calculations**, shows each value once. Inside `COUNT` it does the same job for counting: `COUNT(DISTINCT column)` counts the different values, however many rows each one has.

```sql
SELECT COUNT(*), COUNT(DISTINCT member_id)
FROM visits;
```

The first number counts visit rows; the second counts different members.

Put the two side by side after a join and you can see fan-out: if they differ, some rows repeat the same thing. Use the distinct count to answer "how many members", and count a **key**, never a name: two different people can share a name.

## Example

How many order lines did loyalty customers place, and how many different customers placed them?

```sql
SELECT COUNT(*) AS rows_returned,
       COUNT(DISTINCT c.customer_id) AS customers
FROM customers AS c
JOIN orders AS o ON o.customer_id = c.customer_id;
```

Output:

```
rows_returned  customers
-------------  ---------
112            19
```

The join returns 112 rows, one per order line, but they come from only 19 customers.

## Try it

In `query.sql`, join `customers` to `addresses` with an inner join. Show two numbers, each a whole number: how many rows the join returns, and how many different customers those rows belong to.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The second number counts each customer once, by their key, however many addresses they have.

## Check

The check script grades the whole file as one query. It must return one row of two counts: 14 rows and 10 customers, in either column order. `COUNT(DISTINCT a.customer_id)` (the same after an inner join), `COUNT(1)`, either table first and any aliases pass. Each typical mistake gets its own nudge, and no message prints the answer: `COUNT(*)` twice (14, 14), `COUNT(DISTINCT c.name)` (14, 9: the two Sam Lees merged), `LEFT JOIN` (24, 20: counts customers with no address), and counting `addresses` with no join (15, 11: the address with no customer stays in).
