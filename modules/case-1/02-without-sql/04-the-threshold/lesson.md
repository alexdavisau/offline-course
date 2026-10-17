+++
key = "the-threshold-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*(12(\.0+)?|twelve)(\s+[a-z'’-]+){0,5}\s*'''
match = "regex"
hint = "find when the alert first fired, then count the give-ups at or before that time, including the one at that time."
+++
# Clue 4: The alarm that waited

## What you found

Clue 3 found that `ontime_daily` was rebuilt at 14:00 today, but its newest numbers are for Monday 19 October. The freshness check measured `built_at`, the rebuild time, so it passed every time while the data sat still.

One more safety net was in place: an alert rule, `deliveries_load_gave_up`, that pages the on-call engineer when the load job gives up.

## Concept

**Question:** how many give-ups happened before the alert finally went, counting the one that set it off?

A **threshold** decides how bad something must be before an alert fires. "Alert after 5 failures in a row" ignores a short blip that clears by itself. It also means a real outage stays silent until the fifth failure.

When an alert keeps firing for things that clear themselves, people stop trusting it. That's called **alert fatigue**. Raising the threshold makes the noise stop, but it trades noise for blindness: the next real problem waits longer to be heard.

## Example

A café's fridge alarm sounds after 3 warm readings in a row. Readings this morning:

| taken_at | reading |
|---|---|
| 08:30 | warm |
| 09:00 | warm |
| 09:30 | warm |
| 10:00 | warm |

The alarm went off at **09:30**. Up to and including that reading, there were **3** warm readings. The 10:00 one came after.

## Try it

Every time the alert rule has fired:

| fired_at | routed_to |
|---|---|
| 2026-10-21 22:00 | on-call pager |
| 2026-10-22 02:00 | on-call pager |
| 2026-10-22 06:00 | on-call pager |
| 2026-10-22 10:00 | on-call pager |
| 2026-10-22 14:00 | on-call pager |

And every run of `deliveries_load` that gave up:

| started_at | status |
|---|---|
| 2026-10-20 02:00 | gave_up |
| 2026-10-20 06:00 | gave_up |
| 2026-10-20 10:00 | gave_up |
| 2026-10-20 14:00 | gave_up |
| 2026-10-20 18:00 | gave_up |
| 2026-10-20 22:00 | gave_up |
| 2026-10-21 02:00 | gave_up |
| 2026-10-21 06:00 | gave_up |
| 2026-10-21 10:00 | gave_up |
| 2026-10-21 14:00 | gave_up |
| 2026-10-21 18:00 | gave_up |
| 2026-10-21 22:00 | gave_up |
| 2026-10-22 02:00 | gave_up |
| 2026-10-22 06:00 | gave_up |
| 2026-10-22 10:00 | gave_up |
| 2026-10-22 14:00 | gave_up |

How many give-ups happened up to and including the moment the alert first fired?

Type the number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The alert fired at the same moment as one of the give-ups. Count that one too.

## Check

The answer must be the number 12 (`12 give-ups`, `twelve`, `Twelve.` pass, with up to five words after it; `12 or 13` fails, since a number is not a word): every give-up from Tuesday 02:00 to Wednesday 22:00. 11 (leaving out the one that set it off), 16 (every give-up) and 5 (the alerts) fail.
