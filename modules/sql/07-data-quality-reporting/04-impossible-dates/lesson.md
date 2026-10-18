+++
key = "impossible-dates"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [12, "2026-02-10"],
  [13, "2027-01-05"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Timeliness: dates that can't be true

## Concept

Some dates can't be true, and they're cheap to catch. Two kinds:

- a date **in the future**, after today, can't have happened yet;
- a date **before** something it depends on is impossible too: a library book can't be returned before it was lent.

Dates written year, month, day compare correctly with `<` and `>`, as in **Dates between two days**. A row is bad if either fault holds, so join the two tests with `OR`:

```sql
SELECT loan_id, lent, returned
FROM loans
WHERE returned > '2026-03-16'
  OR returned < lent;
```

When the date a row depends on is in another table, join that table on its key first, then compare the two dates.

Some scorecards count an impossible date as a validity failure, since the value can't be true. This course counts dates with timeliness, so every date rule sits in one place.

## Example

Orders placed before the customer joined the loyalty scheme:

```sql
SELECT o.order_id, o.ordered_at,
  c.joined
FROM orders AS o
JOIN customers AS c
  ON c.customer_id = o.customer_id
WHERE o.ordered_at < c.joined;
```

It returns no rows, so the rule passes.

## Try it

Join `addresses` to `customers`. In `query.sql`, show the `address_id` and `updated_at` of every address updated after `'2026-03-16'`, or updated before its customer joined.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

One `WHERE`, two tests, `OR` between them: a row is bad if either holds. The date each address depends on is the customer's `joined`.

## Check

The query's rows must be two rows: address 12 (2026-02-10, before customer 19 joined on 2026-02-23) and address 13 (2027-01-05, in the future), in any row order and either column order. The two tests in either order, with or without brackets, and `LEFT JOIN` (address 11, whose customer doesn't exist, has a good date: the same rows) pass. Mistakes: `AND` instead of `OR` (0 rows), only the future test (1 row) and only the before-joining test (1 row).
