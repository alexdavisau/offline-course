+++
key = "the-mute-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = "15"
match = "number"
hint = "compare the time the first alert fired with the time the live mute was set."
+++
# Clue 5: Hushed

## What you found

Clue 4 counted 12 give-ups before the first alert, at Wednesday 22:00. Here is why it waited. The alert rule's settings over time:

| changed_on | threshold_consecutive | changed_by_role | reason |
|---|---|---|---|
| 2026-06-01 | 1 | Data engineer | New rule: alert on any give-up. |
| 2026-09-30 | 12 | On-call lead | 38 alerts in September, all cleared by the next run. Alert only after 12 in a row (2 days). |

Under the June setting, the alert would have gone at the first give-up, Tuesday 02:00: **44 hours** earlier.

## Concept

**Question:** how many minutes after the alert was sent was it muted, and what happened to the alerts after that?

A **mute** (also called a suppression) stops a rule's alerts reaching anyone for a set time. The rule still fires, and each alert is still recorded, but nobody is told. A mute set during an incident hides the incident. A mute that lasts for days is a decision nobody else can see, unless it shows up somewhere the team looks.

## Example

A café's door alarm fired at 23:10 and was muted at 23:40, until 07:00 the next morning:

| fired_at | outcome |
|---|---|
| 23:10 | sent |
| 01:10 | suppressed |

It was muted **30 minutes** after it fired, and the alarm at 01:10 reached nobody.

## Try it

This is what the on-call engineer's phone showed when the alert finally went.

![A phone notification at 10 pm on Wednesday saying the delivery load gave up 12 times in a row, with a banner showing it was muted for 72 hours at 10:15 pm.](assets/pager-mute.png)

Tap the image to enlarge it. The notification, Wed 21 Oct, 22:00: "deliveries_load_gave_up: 12 give-ups in a row". Under it, a grey banner: "Muted for 72 h by On-call engineer, 22:15".

Every time the rule fired, and what happened to the alert:

| fired_at | outcome | routed_to |
|---|---|---|
| 2026-10-21 22:00 | sent | on-call pager |
| 2026-10-22 02:00 | suppressed | on-call pager |
| 2026-10-22 06:00 | suppressed | on-call pager |
| 2026-10-22 10:00 | suppressed | on-call pager |
| 2026-10-22 14:00 | suppressed | on-call pager |

The mutes on the rule:

| muted_at | muted_until | muted_by_role | reason |
|---|---|---|---|
| 2026-09-12 03:10 | 2026-09-13 03:10 | On-call engineer | Flaky: cleared itself again. |
| 2026-10-21 22:15 | 2026-10-24 22:15 | On-call engineer | Flaky: this rule fired 38 times last month and every one cleared itself. |

How many **minutes** after the first alert was sent was it muted?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The first alert's `fired_at` and the live mute's `muted_at` are on the same evening.

## Check

The answer must be the number 15 (`15 minutes`, `fifteen` pass): sent at 22:00, muted at 22:15. 72 (the mute's length, in hours), 4 (the suppressed alerts) and 30 (the Example) fail.
