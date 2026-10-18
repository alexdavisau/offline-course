+++
key = "freshness"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$LESSON_DIR/check.py\" q1"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Timeliness: how old is the newest row?

## Concept

**Timeliness** asks: is the data recent enough? One check measures the age of the newest row: find the latest date with `MAX`, then count the days from it to today.

Dates are stored as text, and text can't be subtracted. `julianday()` turns a date into a day number, and day numbers subtract properly:

```sql
SELECT julianday('2026-01-31')
  - julianday('2026-01-01');
```

That gives `30.0`, the days between them.

For "today", these exercises use a **fixed** date, `'2026-03-16'`: the day after the café's last order. Today's real date changes every day, and so would your answer.

If a column holds a time as well as a date, take the day with `date(...)` first, as in **Picking out the date**, so the answer is in whole days.

A rule then says how old the newest row may be, such as "no more than 7 days".

## Example

How old is the newest order?

```sql
SELECT julianday('2026-03-16')
  - julianday(date(MAX(ordered_at)))
  AS days_old
FROM orders;
```

Press **Run** to try queries like this one. Output:

```
days_old
--------
     1.0
```

The last order was on 15 March, one day before the fixed today.

## Try it

`joined` in `customers` is a plain date, with no time. In `query.sql`, show one number: how many days before `'2026-03-16'` the most recent customer joined. It's a whole number of days; `julianday` shows it with `.0` on the end, which is fine.

Press **Run** to see the result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Today minus the newest date, in that order: the other way round gives a negative age.

## Check

The check script grades the whole file as one query. It must return one row holding 15 (the newest `joined` is 2026-03-01), as `15` or `15.0`. `julianday('2026-03-16') - julianday(MAX(joined))`, the same with `date(...)` round `MAX(joined)`, and `CAST(... AS INTEGER)` pass. A typed-in number fails, `FROM` or not (`SELECT 15;`, `SELECT 15 FROM customers LIMIT 1`): the check runs the query again with every second row of every table deleted, and a right answer that doesn't change fails with "count from the data", and so does any query that uses today's real date: its answer would change every day. Each typical mistake gets its own nudge, and no message prints the answer: the subtraction reversed (−15), `MIN` instead of `MAX` (395), and text subtraction without `julianday` (0).
