+++
key = "counted-twice"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows counted-twice"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < query.sql"]
+++
# Clue 3: Counted twice

## Concept

**Question:** how many rows does the board pack's feed have, and how many different customers are in it?

Every table has a **grain**: what one row stands for. One row per customer, one row per address, one row per order.

When you join two tables, each match makes its own row. If a customer has two matching rows on the other side, that customer comes out twice, and the result's grain is no longer "one row per customer".

**Reading the query.** `COUNT(*)` counts rows. `COUNT(DISTINCT customer_id)` counts different values of `customer_id`, so each customer counts once however many rows they have. A `SELECT` can show several counts side by side, separated by commas.

## Example

A made-up vet clinic joins `pets` to `vaccinations`. Three pets have had five vaccinations between them, so the join has five rows:

```sql
SELECT COUNT(*), COUNT(DISTINCT pet_id)
FROM pet_vaccinations;
```

Output:

```
COUNT(*)  COUNT(DISTINCT pet_id)
--------  ----------------------
5         3
```

Five rows, but only three pets. (This one isn't in the case database: it's here to show the pattern.)

## Try it

The starter in `query.sql` counts the rows in `board_pack_customers`, the feed behind the slide. Press **Run**: it's the slide's number.

Add a second column that counts each customer only once (each count is a whole number), so you can compare the two.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Going further

Which table brought the extra rows? Try this in the editor and press **Run**:

```sql
SELECT address_type, COUNT(*)
FROM addresses
GROUP BY address_type;
```

It counts the rows of each `address_type` (clue 4 explains `GROUP BY`). Then read the billing systems analyst's comment on `addresses`, posted 1 July 2026: "addresses now holds postal addresses too. Filter on address_type = 'supply' for one row per customer." It has no replies.

## Hint

`COUNT(*)` counts rows. The Concept shows a count that counts each customer once.

## Check

`casecheck.py rows counted-twice` runs the query on a fresh seed. It passes one row holding 63 and 45, in either column order (`COUNT(DISTINCT customer_id)` or `COUNT(DISTINCT name)`, since names are unique). Nudges: `(63, 5)` "counts regions, not customers"; one column of 63 "add a second column"; one column of 45 "keep COUNT(*) as well"; 48 "count the feed, as the slide does"; several rows "no GROUP BY". The query must read from a table: `SELECT 63, 45;` fails with "count from the data".
