+++
key = "the-mute"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows the-mute"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/dashboard.sql'\" < query.sql"]
+++
# Clue 5: Hushed

## What you found

Clue 4 counted 12 give-ups before the first alert, at Wednesday 22:00. Here is why it waited. The alert rule's settings over time:

```sql
SELECT changed_on, threshold_consecutive, changed_by_role, reason
FROM alert_rule_history;
```

| changed_on | threshold_consecutive | changed_by_role | reason |
|---|---|---|---|
| 2026-06-01 | 1 | Data engineer | New rule: alert on any give-up. |
| 2026-09-30 | 12 | On-call lead | 38 alerts in September, all cleared by the next run. Alert only after 12 in a row (2 days). |

Under the June setting, the alert would have gone at the first give-up, Tuesday 02:00: **44 hours** earlier.

And this is what the on-call engineer's phone showed when it finally did go.

![A phone notification at 10 pm on Wednesday saying the delivery load gave up 12 times in a row, with a banner showing it was muted for 72 hours at 10:15 pm.](assets/pager-mute.png)

Tap the image to enlarge it. The notification, Wed 21 Oct, 22:00: "deliveries_load_gave_up: 12 give-ups in a row". Under it, a grey banner: "Muted for 72 h by On-call engineer, 22:15".

## Concept

**Question:** what happened to each alert after the rule fired?

A **mute** (also called a suppression) stops a rule's alerts reaching anyone for a set time. The rule still fires, and each alert is still recorded, but nobody is told. A mute set during an incident hides the incident. A mute that lasts for days is a decision nobody else can see, unless it shows up somewhere the team looks.

**Reading the query.** `alert_events` has one row each time the rule fired, with its `outcome`: `sent` (someone was told) or `suppressed` (held back by a mute). The starter lists the outcome of every alert.

## Example

When did the rule fire, and where did it send each alert?

```sql
SELECT fired_at, routed_to
FROM alert_events;
```

Output:

```
    fired_at       routed_to
----------------  -------------
2026-10-21 22:00  on-call pager
2026-10-22 02:00  on-call pager
2026-10-22 06:00  on-call pager
2026-10-22 10:00  on-call pager
2026-10-22 14:00  on-call pager
```

Five alerts since Wednesday night, all to the on-call pager: the right place.

## Try it

The starter in `query.sql` lists the outcome of each alert. Press **Run** to see it.

Change the query so it shows how many alerts had each outcome: one row per outcome, with its count (a whole number).

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Going further

Is the mute still on? Try this in the editor and press **Run**:

```sql
SELECT muted_at, muted_until, muted_by_role, reason
FROM mutes
WHERE muted_until > '2026-10-22 14:45';
```

## Hint

Clue 2 counted runs by how they ended. This is the same shape, on alerts.

## Check

`casecheck.py rows the-mute` runs the query on a fresh seed. It passes `(sent, 1)` and `(suppressed, 4)`, in any row or column order; aliases pass, and `outcome AS n, COUNT(*) AS outcome` fails ("the column named outcome holds another column's values"). Nudges: the starter's one column ("the answer has 2"); `COUNT(*)` without `GROUP BY` (one row of 5: "counts all five alerts together"); `GROUP BY routed_to` (the same); 5 rows of detail.
