+++
key = "price-list"
work_area = "editor"
editable = ["pack.sql"]
project = true
builds_on = ["select-columns", "what-is-an-expression", "arithmetic", "aliases", "what-is-a-function", "rounding", "distinct", "case-when"]

[check]
type = "criteria"

[[check.items]]
name = "question 1: the price list, with GST"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[[check.items]]
name = "question 2: every item in its price band"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q2"]
timeout_secs = 15

[[check.items]]
name = "question 3: the bands in each category"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q3"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" -cmd \".echo on\" < pack.sql"]
+++
# Project: the café price list

## Concept

This is the chapter's project. There's no new idea in it: you'll use the chapter's calculations, names, `DISTINCT` and `CASE` together to make the café's new price list.

`pack.sql` holds three questions as comments. Write one query under each, and end each query with `;`. Keep the `-- Question` lines: the check uses them to find your answers. The questions name the columns they want, so use those names with `AS`.

## Example

One step of the pattern, on different data: label the first four orders by where they were paid.

```sql
SELECT order_id,
  CASE WHEN paid_by = 'cash'
       THEN 'till'
       ELSE 'terminal'
  END AS paid_at
FROM orders
WHERE order_id <= 4;
```

**Run** shows each query, then its result:

```
order_id  paid_at
--------  --------
       1  terminal
       2  terminal
       3  terminal
       4  till
```

## Try it

Answer the three questions in `pack.sql`, one query each:

1. **The price list with GST:** for every item, `item` (its name), `price`, and `price_with_gst`: the price plus 10%, rounded to 2 decimal places.
2. **The price bands:** for every item, `item` and `band`. The band is `budget` under $5, `standard` from $5 up to (not including) $12.50, and `premium` at $12.50 or more.
3. **The bands in each category:** each different pair of `category` and `band`, once each.

Press **Run** to see all three results, then press **Check**. Each goal ticks off on its own, so you can check after each question. Press **Reset** to go back to the starting file.

## Hint

For question 3, start from your question 2 query: swap the name for the category, and make each row appear only once.

## Check

Three named goals, one per question. Each finds the query under its `-- Question N` line in `pack.sql`, runs it on the café data and compares the rows in any order. Capitals, spacing, a missing `;` and the order of the columns don't matter.

- **question 1: the price list, with GST:** all 19 items with their price and `ROUND(price * 1.1, 2)`, with the columns named `item` and `price_with_gst`. Unrounded, it fails on rows such as Mocha's 6.050000000000001.
- **question 2: every item in its price band:** all 19 items with `budget`, `standard` or `premium`, named `item` and `band`. Both edges hold items: `<= 5` puts the $5 items in the wrong band, and `<= 12.5` makes the $12.50 Bacon and egg roll `standard`, so both fail.
- **question 3: the bands in each category:** the 7 different category and band pairs, with the band named `band`. Without `DISTINCT` there are 19 rows, which fails.

It draws on: Choosing columns with SELECT, What an expression is, Arithmetic in a query, Naming columns with AS, What a function is, Rounding numbers, Each value once with DISTINCT, and Choosing a value with CASE.
