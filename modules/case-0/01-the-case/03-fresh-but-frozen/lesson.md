+++
key = "fresh-but-frozen"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/boardpack.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  [1004, "Marcus Webb"],
  [1012, "Oscar Bennett"],
  [1026, "Jonah Fielding"],
  [1038, "Tom Hennessy"],
  [1045, "Clara Schmidt"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < query.sql"]
+++
# Clue 2: Fresh but frozen

## What you found

Clue 1 led to `customers_v1`, a deprecated table still feeding the board pack. Here is its catalogue page.

![Catalogue page for customers_v1, marked deprecated and replaced by customers, last refreshed at 1 am today, with an unanswered question from a junior analyst.](assets/catalogue-v1.png)

Tap the image to enlarge it. The page says: **customers_v1**, *Deprecated*, replaced by `customers`, last refreshed 12 Oct 2026 01:00 (healthy). Two comments:

> **Data engineer**, 31 Mar 2026, 16:05: "Deprecated: please move to customers. This table keeps refreshing for the hardship letters job until that job moves." (2 replies)
>
> **Junior analyst, Finance**, 18 Sep 2026, 10:42: "Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!" (No replies)

## Concept

**Question:** which customers does `customers_v1` still call active, although billing has closed them?

**Fresh is not the same as right.** A table can refresh every night and still carry a column that nobody keeps up to date any more. `last_refreshed` tells you when the table was last loaded. It doesn't tell you whether every column in it is still maintained.

**Reading the query.** `customers` is the current customer list, read straight from billing. The starter joins the old table, `customers_v1` (called `v`), to it (called `c`) on `customer_id`, so each customer comes back with both tables' `status`: `'active'` or `'closed'`. The `WHERE` keeps a row only when both conditions joined by `AND` are true.

## Example

The catalogue's row for `customers_v1`:

```sql
SELECT name, status, deprecated_on, last_refreshed
FROM catalog_objects
WHERE name = 'customers_v1';
```

Output:

```
    name        status    deprecated_on   last_refreshed
------------  ----------  -------------  ----------------
customers_v1  deprecated  2026-03-31     2026-10-12 01:00
```

Deprecated in March, yet refreshed at 1 am today. To a dashboard that watches refresh times, it looks perfectly healthy.

## Try it

The starter in `query.sql` lists the 40 customers both tables agree are active. Press **Run** to see them.

Change the query so it lists only the customers where the two tables **disagree**: `customers_v1` says active, but the current list says closed.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

You want the rows where the two tables tell different stories. Change one condition, not both.

## Check

`sql_rows` on the seed, any row order and column order: the 5 customers v1 still calls active but billing has closed (1004 Marcus Webb, 1012 Oscar Bennett, 1026 Jonah Fielding, 1038 Tom Hennessy, 1045 Clara Schmidt). `c.status = 'closed'`, `<> 'active'`, `!=`, `v.status <> c.status`, `c.closed_on IS NOT NULL` and `billing_accounts` in place of `customers` all pass. The starter returns 40 rows; every closed account in billing returns 8 (three closed before 31 March, and v1 knows about those).
