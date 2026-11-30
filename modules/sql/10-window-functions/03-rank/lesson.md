+++
key = "rank"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "python"
script = "check.py"
args = ["q1"]
timeout_secs = 15

[run]
sql = "query.sql"
seed = "../../_data/cafe.sql"
+++
# Ties share a place: RANK

## Concept

In a race, two runners who cross the line together share second place, and the next runner is fourth: nobody is third. `RANK()` numbers rows that way. Rows that tie in the `OVER` order get the same number, and the next row skips ahead by the number that tied:

```sql
SELECT team, wins,
  RANK() OVER (ORDER BY wins DESC) AS place
FROM ladder;
```

Wins of 9, 7, 7 and 5 give places 1, 2, 2 and 4.

`ROW_NUMBER` (from **Numbering rows with ROW_NUMBER**) would give the tied teams 2 and 3, in no fixed order, which isn't fair to either. There's also `DENSE_RANK()`, which closes the gap (1, 2, 2, 3); a ladder or a leaderboard usually wants `RANK`.

## Example

The teas, dearest first, with both numberings side by side:

```sql
SELECT name, price,
  RANK() OVER (ORDER BY price DESC) AS r,
  ROW_NUMBER() OVER (ORDER BY price DESC) AS n
FROM items
WHERE category = 'tea';
```

Press **Run** to try queries like this one. Output:

```
      name         price  r  n
-----------------  -----  -  -
Matcha latte         6.0  1  1
Chai latte           5.5  2  2
English breakfast    4.5  3  3
Peppermint tea       4.5  3  4
```

## Try it

The café wants a leaderboard of its busiest customers. In `query.sql`, show the `customer_id`, `name` and `order_lines` (how many order lines, a whole number) of each customer with **6 or more** order lines, and a `place` column: 1 for the most order lines, with tied customers sharing a place.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Group the order lines by customer and keep the groups with `HAVING`, then rank on the count: `RANK() OVER (ORDER BY COUNT(*) DESC)`. A window function can use an aggregate, because it runs after the grouping.

## Check

The check script grades the whole file as one query. Its rows must be the 11 customers with 6 or more order lines and their places (Ethan Brown and Aisha Rahman 10, place 1; Isla Chen 8, place 3; the two Sam Lees and Priya Natarajan 7, place 4; Hana Sato, Mateo Garcia, Hamish Campbell, Grace Kim and Oliver Nguyen 6, place 7), in any row order and any column order. `RANK() OVER (ORDER BY COUNT(*) DESC)` straight on the grouped query, or `RANK()` over a CTE or derived table of counts, and `COUNT(o.order_id)` pass. Mistakes, each with its own nudge: `DENSE_RANK` (Isla Chen in place 2), `ROW_NUMBER` (the tied customers apart), an ascending order (the fewest order lines first), and `> 6` (too few rows). Grouping by `name` merges the two Sam Lees and fails on the row count.
