+++
key = "wrong-clock-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "find the newest day in the table, then count the days from it to Thursday 22 October."
+++
# Clue 3: The wrong clock

## What you found

Clue 2 found that `deliveries_load` gave up 16 times in a row, from Tuesday 02:00, and logged every one at `INFO`, the routine level nobody on call watches. Yet the tile kept its green 99%. Something should have noticed that its data was getting old: `ontime_daily` has a **freshness check**, an automatic test that the table is up to date.

## Concept

**Question:** the freshness check says `ontime_daily` is half an hour old. How many days old is its newest data?

A table holding dated figures has two kinds of time:

- **Load time:** when a job last wrote the table.
- **Data time:** the moment the data describes, such as the day the deliveries happened.

A freshness check pointed at load time passes for as long as the job keeps running, even if each run only rewrites the same old data.

## Example

A weather board in a train station shows rainfall from `rain_daily`, which is rebuilt every hour:

| day | rain_mm | rebuilt_at |
|---|---|---|
| 2026-10-11 | 4 | 2026-10-14 08:00 |
| 2026-10-12 | 0 | 2026-10-14 08:00 |

At 08:30 on Wednesday 14 October, the load time says the table is half an hour old. The data time says its newest day is 12 October: **2 days** before.

## Try it

The freshness check's three most recent results:

| checked_at | measured_column | age_hours | result |
|---|---|---|---|
| 2026-10-22 14:30 | built_at | 0.5 | pass |
| 2026-10-22 10:30 | built_at | 0.5 | pass |
| 2026-10-22 06:30 | built_at | 0.5 | pass |

All 22 checks this week passed. Here is `ontime_daily` again, with both of its times:

| day | pct | built_at |
|---|---|---|
| 2026-10-15 | 99.1 | 2026-10-22 14:00 |
| 2026-10-16 | 98.9 | 2026-10-22 14:00 |
| 2026-10-19 | 99.1 | 2026-10-22 14:00 |

At 14:30 on Thursday 22 October, the check said the table was 0.5 hours old. Going by the `day` column instead, how many **days** old is its newest data?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The check looked at `built_at`. Look at `day` instead, and take the newest one.

## Check

The answer must be the number 3 (`3 days`, `three` pass): from Monday 19 to Thursday 22 October. 0.5 (the check's own answer), 0, 4 and 7 (from the 15th) fail.
