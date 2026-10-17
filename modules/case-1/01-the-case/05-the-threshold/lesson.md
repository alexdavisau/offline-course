+++
key = "the-threshold"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows the-threshold"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < query.sql"]
+++
# Clue 4: The alarm that waited

## What you found

Clue 3 found that `ontime_daily` was rebuilt at 14:00 today, but its newest numbers are for Monday 19 October. The freshness check measured `built_at`, the rebuild time, so it passed every time while the data sat still.

One more safety net was in place: an alert rule, `deliveries_load_gave_up`, that pages the on-call engineer when the load job gives up. Every time the rule fired is in `alert_events`.

## Concept

**Question:** how many give-ups happened before the alert finally went, counting the one that set it off?

A **threshold** decides how bad something must be before an alert fires. "Alert after 5 failures in a row" ignores a short blip that clears by itself. It also means a real outage stays silent until the fifth failure.

When an alert keeps firing for things that clear themselves, people stop trusting it. That's called **alert fatigue**. Raising the threshold makes the noise stop, but it trades noise for blindness: the next real problem waits longer to be heard.

**Reading the query.** Times written `YYYY-MM-DD HH:MM` compare in time order, so `started_at <= '…'` keeps the runs that started at or before that moment. `AND` keeps a row only when both conditions are true.

## Example

A café's fridge alarm sounds after 3 warm readings in a row. It went off at 09:30. How many warm readings were there, up to and including that one?

```sql
SELECT COUNT(*)
FROM fridge_readings
WHERE reading = 'warm'
  AND taken_at <= '2026-10-14 09:30';
```

Output:

```
COUNT(*)
--------
3
```

(This one isn't in the case database: it's here to show the pattern.)

## Try it

First find when the alert first fired. Replace the starter with this, and press **Run**:

```sql
SELECT event_id, fired_at FROM alert_events;
```

Then press **Reset** to get the starter back. Put the first alert's time where it says `YYYY-MM-DD HH:MM`, keeping the quotes, and press **Run** to see the count.

Press **Check** when you have it.

## Hint

Copy the time exactly as `alert_events` writes it, and check the comparison counts the run that set the alert off.

## Check

`casecheck.py rows the-threshold` runs the query on a fresh seed. It passes one value, 12. `<= (SELECT MIN(fired_at) FROM alert_events)`, `'2026-10-21 22:00:00'` and the mute time `'2026-10-21 22:15'` pass (no run starts between 22:00 and 22:15, so it's still the right count). Nudges: `<` instead of `<=` (11: "count the run that triggered the alert too"); no time filter, or the last alert's time (16); the placeholder left in ("put the first alert's time in place of YYYY-MM-DD HH:MM"); a time not written like `2026-10-21 22:00` (`21/10/2026 22:00`, `2026/10/21`, `Wed 22:00`); the date without the time (6); no status filter (18 or 22); `'Gave_up'` in capitals (0). A typed-in `SELECT 12;` fails ("your query needs a FROM").
