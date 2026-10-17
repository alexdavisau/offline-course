+++
key = "upstream"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/boardpack.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["customers_v1", "deprecated"],
  ["addresses", "current"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < query.sql"]
+++
# Clue 1: Upstream

## Concept

**Question:** what feeds the board pack's feed, and what state is each of those objects in?

A **deprecated** object has been replaced and should no longer be used. It may still exist, and it may even still update, but its owner has said "use the new one instead". A data catalogue marks it with a badge.

**Reading the query.** The case database has a `lineage_edges` table, one row per arrow: `upstream` feeds `downstream`. It also has `catalog_objects`, one row per object, with its `status` (`current` or `deprecated`). The starter **joins** the two: `JOIN … ON o.name = e.upstream` matches each arrow with the catalogue row of the object at its upstream end, so every feeder comes back with its status.

## Example

What feeds the `customers` list?

```sql
SELECT e.upstream, o.status
FROM lineage_edges e
JOIN catalog_objects o ON o.name = e.upstream
WHERE e.downstream = 'customers';
```

Output:

```
    upstream      status
----------------  -------
billing_accounts  current
```

One hop up from `customers` is `billing_accounts`, and it's current. Press **Run** on the starter in the editor to see what feeds the slide.

## Try it

The starter in `query.sql` lists what feeds `board_pack_slide`: one object, one hop up.

Go one more hop up. Change the name in the `WHERE` so the query lists what feeds **the slide's feed**.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Evidence

When your query is done, here is the catalogue page of the deprecated table you found.

![Catalogue page for customers_v1, marked deprecated and replaced by customers, last refreshed at 1 am today, with an unanswered question from a junior analyst.](assets/catalogue-v1.png)

The page says: **customers_v1**, *Deprecated*, replaced by `customers`, last refreshed 12 Oct 2026 01:00 (healthy). Two comments:

> **Data engineer**, 31 Mar 2026, 16:05: "Deprecated: please move to customers. This table keeps refreshing for the hardship letters job until that job moves." (2 replies)
>
> **Junior analyst, Finance**, 18 Sep 2026, 10:42: "Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!" (No replies)

## Hint

Your first run tells you the name of the next object up. Put that name in the `WHERE`.

## Check

`sql_rows` on the seed, any row order and any column order: exactly the two feeders of `board_pack_customers`, `(customers_v1, deprecated)` and `(addresses, current)`. `IN ('board_pack_customers')`, `LIKE`, double quotes and any capitals in keywords pass. The starter returns 1 row ("query returned 1 rows, expected 2"); listing both the slide and the feed returns 3.
