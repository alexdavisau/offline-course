+++
key = "limit"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = true
expected = [
  ["Avocado toast", 16],
  ["Bacon and egg roll", 12.5],
  ["Ham and cheese croissant", 8.5],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Just the first few with LIMIT

## Concept

`LIMIT` followed by a number keeps only that many rows, from the top of the result. It goes last, after `ORDER BY`:

```sql
SELECT name, price
FROM items
ORDER BY price
LIMIT 1;
```

That gives the cheapest item. Sorting first and then keeping the top few is how you answer "the top 3" or "the 5 newest" questions.

Without `ORDER BY`, `LIMIT` still keeps that many rows, but the database doesn't promise which ones.

## Example

The three customers who have had a loyalty card the longest:

```sql
SELECT name, joined
FROM customers
ORDER BY joined
LIMIT 3;
```

Output:

```
    name         joined
-------------  ----------
Mia Thompson   2025-02-14
Oliver Nguyen  2025-03-03
Sam Lee        2025-03-21
```

## Try it

In `query.sql`, show the `name` and `price`, in that order, of the **three most expensive** items, most expensive first.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If you got the three cheapest, the sort is the wrong way round. Which word sorts largest first? If the check says 19 rows, `LIMIT` is missing: keep only three.

## Check

The query's rows must be exactly Avocado toast (16), Bacon and egg roll (12.5) and Ham and cheese croissant (8.5), in that order.
