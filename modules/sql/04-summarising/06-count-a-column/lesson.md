+++
key = "count-a-column"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
expected = [[20, 17, 3]]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Counting values with COUNT(column)

## Concept

Put a column name inside `COUNT` to count the values in it, not the rows: `COUNT(suburb)` counts the customers whose suburb is recorded.

An aggregate is a value like any other, so it can go in a calculation. Taking one count from another counts the gaps:

```sql
COUNT(*) - COUNT(suburb)
```

is the number of rows where `suburb` is NULL.

## Example

Among the first ten orders, how many had a loyalty card?

```sql
SELECT COUNT(*), COUNT(customer_id)
FROM orders
WHERE order_id <= 10;
```

Output:

```
COUNT(*)  COUNT(customer_id)
--------  ------------------
      10                   8
```

Ten orders, but only eight with a `customer_id`: the other two were walk-ins.

## Try it

How complete is the café's email list? In `query.sql`, show one row from `customers` with three whole numbers, in this order: how many customers there are, how many have an email, and how many don't.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The third number is the first minus the second.

## Check

The query must return one row: 20, 17 and 3, in that order. Aliases pass, and so does `SUM(email IS NULL)` for the third number. `COUNT(email)` for the first number, or `COUNT(suburb)` for the third, fails on the values; only two numbers fails on the column count.
