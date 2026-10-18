+++
key = "gave-up"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows gave-up"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < query.sql"]
+++
# Clue 2: The job that gave up politely

## What you found

Clue 1 found that the tile is showing an old day under the word "today". Something upstream stopped bringing new data. The catalogue's lineage for the tile, from the source down:

```
depot_api → deliveries_load → wh_depot_daily → build_ontime_daily → ontime_daily → On-time deliveries today
```

`depot_api` is the depot scanner system. `deliveries_load` is a job that copies its daily totals into the warehouse table `wh_depot_daily`, every 4 hours from 02:00. Every run of the job is logged in `pipeline_runs`.

## Concept

**Question:** how did the load job's runs end this week, and at what log level?

A job can **fail**: it stops, and says so. Or it can **give up**: it stops quietly, planning to try again next time. Each run writes a line to the job's **log**, and every line has a **log level**. `INFO` means routine, nothing to see. `ERROR` means something broke. People on call (the ones who get woken up) watch for `ERROR`, so the level decides who notices.

**Reading the query.** `GROUP BY status` makes one group for each different value of `status`, and `COUNT(*)` counts the rows in each group, so the result has one row per group. `GROUP BY` can list several columns, separated by commas: then there's one group for each combination of their values.

## Example

How many attempts did each run take?

```sql
SELECT attempts, COUNT(*)
FROM pipeline_runs
GROUP BY attempts;
```

Output:

```
attempts  COUNT(*)
--------  --------
       1         6
       4        16
```

Six runs worked first time. Sixteen took four attempts: the first try and three retries. Every one of those sixteen ended with the same message: "depot API not responding after 3 retries; will try again next run".

## Try it

The starter in `query.sql` counts the job's runs by how they ended. Press **Run** to see it.

Change the query so it also shows each group's `log_level`.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Each row of the result is one group. Should a run's log level make a difference to which group it's in?

## Check

`casecheck.py rows gave-up` runs the query on a fresh seed. It passes `(gave_up, INFO, 16)` and `(success, INFO, 6)`, in any row or column order. `log_level` added to the `SELECT` only (SQLite allows it, and the rows are the same), `GROUP BY log_level, status` and aliases pass; `status AS log_level, log_level AS status` fails ("the column named log_level holds status' values"). Nudges: the starter's two columns ("the answer has 3"); a `WHERE status = 'gave_up'` (one row: "only the give-ups"); `GROUP BY log_level` alone (one group of 22); no `COUNT` and no `GROUP BY` (22 rows).
