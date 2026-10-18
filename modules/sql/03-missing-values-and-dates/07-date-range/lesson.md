+++
key = "date-range"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/cafe.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [41, "2026-03-07 07:34"],
  [49, "2026-03-07 14:25"],
  [50, "2026-03-08 07:13"],
  [52, "2026-03-08 08:50"],
  [54, "2026-03-08 10:21"],
  [55, "2026-03-08 10:25"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/cafe.sql'\" < query.sql"]
+++
# Dates between two days

## Concept

Dates written year, month, day compare like ordinary text, so `<`, `>=` and the rest work on them: `joined < '2026-01-01'` means "joined before 2026".

`BETWEEN low AND high` is a short way to write `>= low AND <= high`. It **includes both ends**:

```sql
WHERE joined BETWEEN
  '2026-01-01' AND '2026-01-31'
```

Watch out when the column holds a time as well. `'2026-03-03 07:30'` comes **after** `'2026-03-03'` (it's longer, and starts the same), so `BETWEEN '2026-03-02' AND '2026-03-03'` misses every order on the 3rd. Two safe ways round it:

- stop **before the next day**: `ordered_at >= '2026-03-02' AND ordered_at < '2026-03-04'`;
- or compare just the day: `date(ordered_at) BETWEEN '2026-03-02' AND '2026-03-03'`.

## Example

```sql
SELECT name, joined
FROM customers
WHERE joined BETWEEN
  '2026-01-01' AND '2026-01-31';
```

Output:

```
     name          joined
---------------  ----------
Hamish Campbell  2026-01-12
Isla Chen        2026-01-28
```

`joined` has no time, so `BETWEEN` is safe here.

## Try it

In `query.sql`, show the `order_id` and `ordered_at` of every order paid by `cash` over the weekend of Saturday 7 and Sunday 8 March 2026.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If none of Sunday's orders came back, the times are the trouble: see the warning in the Concept.

## Check

The query's rows must be the six cash orders on 7 and 8 March (41, 49, 50, 52, 54 and 55) with their `ordered_at`, in any row order and either column order. `>= '2026-03-07' AND < '2026-03-09'`, `date(ordered_at) BETWEEN …`, and `BETWEEN '2026-03-07' AND '2026-03-08 23:59'` all pass. `BETWEEN '2026-03-07' AND '2026-03-08'` returns only Saturday's 2 rows and fails.
