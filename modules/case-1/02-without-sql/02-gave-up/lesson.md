+++
key = "gave-up-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*(16(\.0+)?|sixteen)(\s+[a-z'’-]+){0,5}\s*'''
match = "regex"
hint = "count only the runs whose status is gave_up."
+++
# Clue 2: The job that gave up politely

## What you found

Clue 1 found that the tile is showing an old day under the word "today". Something upstream stopped bringing new data. The catalogue's lineage for the tile, from the source down:

```
depot_api → deliveries_load → wh_depot_daily → build_ontime_daily → ontime_daily → On-time deliveries today
```

`depot_api` is the depot scanner system. `deliveries_load` is a job that copies its daily totals into the warehouse table `wh_depot_daily`, every 4 hours from 02:00.

## Concept

**Question:** how did the load job's runs end this week, and at what log level?

A job can **fail**: it stops, and says so. Or it can **give up**: it stops quietly, planning to try again next time. Each run writes a line to the job's **log**, and every line has a **log level**. `INFO` means routine, nothing to see. `ERROR` means something broke. People on call (the ones who get woken up) watch for `ERROR`, so the level decides who notices.

## Example

A café's nightly backup job, this week:

| night | status | log_level |
|---|---|---|
| Mon | success | INFO |
| Tue | gave_up | INFO |
| Wed | failed | ERROR |
| Thu | success | INFO |

Two nights went wrong, but someone watching for `ERROR` sees only **1** of them: Wednesday's.

## Try it

The run log of `deliveries_load`, every run this week:

| started_at | status | attempts | log_level |
|---|---|---|---|
| 2026-10-19 02:00 | success | 1 | INFO |
| 2026-10-19 06:00 | success | 1 | INFO |
| 2026-10-19 10:00 | success | 1 | INFO |
| 2026-10-19 14:00 | success | 1 | INFO |
| 2026-10-19 18:00 | success | 1 | INFO |
| 2026-10-19 22:00 | success | 1 | INFO |
| 2026-10-20 02:00 | gave_up | 4 | INFO |
| 2026-10-20 06:00 | gave_up | 4 | INFO |
| 2026-10-20 10:00 | gave_up | 4 | INFO |
| 2026-10-20 14:00 | gave_up | 4 | INFO |
| 2026-10-20 18:00 | gave_up | 4 | INFO |
| 2026-10-20 22:00 | gave_up | 4 | INFO |
| 2026-10-21 02:00 | gave_up | 4 | INFO |
| 2026-10-21 06:00 | gave_up | 4 | INFO |
| 2026-10-21 10:00 | gave_up | 4 | INFO |
| 2026-10-21 14:00 | gave_up | 4 | INFO |
| 2026-10-21 18:00 | gave_up | 4 | INFO |
| 2026-10-21 22:00 | gave_up | 4 | INFO |
| 2026-10-22 02:00 | gave_up | 4 | INFO |
| 2026-10-22 06:00 | gave_up | 4 | INFO |
| 2026-10-22 10:00 | gave_up | 4 | INFO |
| 2026-10-22 14:00 | gave_up | 4 | INFO |

The runs that worked logged "loaded depot totals". Every other run logged "depot API not responding after 3 retries; will try again next run".

How many runs gave up?

Type the number in the answer box, then press **Check**. Press **Reset** to clear your answer.

Then look at the `log_level` column: which of these runs would someone watching for `ERROR` have seen?

## Hint

A run that gave up says so in its `status`.

## Check

The answer must be the number 16 (`16 runs`, `16 give-ups`, `sixteen` pass, with up to five words after it; `16 or 17` fails, since a number is not a word): every run from Tuesday 02:00 on. 22 (every run), 6 (the ones that worked) and 4 (the attempts) fail.
