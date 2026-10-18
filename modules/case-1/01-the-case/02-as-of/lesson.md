+++
key = "as-of"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows as-of"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < query.sql"]
+++
# Clue 1: What day is "today"?

## Concept

**Question:** which day's figure is the tile really showing?

Every number describes a moment: its **as-of** date (or "as at" time). "99% on time" means nothing until you know *when* it was 99%. A tile that shows its as-of date can tell you it's old. A tile without one can't.

Some dashboards are set to **show the last good value** when today's figure isn't ready, so the tile is never blank. Without an as-of date, that last good value looks exactly like a live one.

**Reading the query.** The starter is the tile's own query. `ontime_daily` has one row per day, with that day's on-time percentage in `pct`. `ORDER BY day DESC` sorts the rows by `day`, newest first (`DESC` means descending), and `LIMIT 1` keeps only the first row. The tile shows whatever that row's `pct` is, under the word "today".

## Example

The catalogue keeps comments on each object. Here are the comments on the tile:

```sql
SELECT posted_at, author_role, body
FROM catalog_comments
WHERE object_name = 'On-time deliveries today';
```

Output (one block per row, because the comments are long):

> **2026-09-02 09:15** · Operations manager
>
> Can we drop the "as at" timestamp? It clutters the tile on the big screen.

> **2026-10-21 11:20** · Graduate analyst, Customer service
>
> Customer service took about 140 late-parcel calls yesterday, but this tile still says 99%. Is it live?

The first comment got one reply, and the timestamp came off the tile in September. The second, posted on Wednesday morning, has no replies.

## Try it

The starter in `query.sql` is the tile's query. Press **Run**: it shows 99.1, the number on the big screen.

Keep the tile's ordering, and change the query so it shows the `day` as well as the `pct`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The tile's query already picks the row. You only need to see more of it.

## Check

`casecheck.py rows as-of` runs the query on a fresh seed. It passes one row, `(2026-10-19, 99.1)`, in either column order; `99.10` as text matches 99.1. `WHERE day = (SELECT MAX(day) FROM ontime_daily)` and `SELECT MAX(day), pct` pass. Aliases are fine, but swapped ones fail: `day AS pct, pct AS day … ORDER BY day DESC` sorts by the alias, so it gets "isn't the one the tile picks"; `… ORDER BY ontime_daily.day DESC` gets "the column named pct holds day's values". Nudges: `ORDER BY pct DESC` or `ORDER BY day` gives `(2026-10-15, 99.1)` ("isn't the one the tile picks"); no `LIMIT` gives 3 rows; `SELECT *` gives 5 columns ("the answer has 2: the day and the pct"); `deliveries` in place of `pct`. A typed-in `SELECT '2026-10-19', 99.1;` fails ("your query needs a FROM").
