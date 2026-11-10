+++
key = "fix-deadlines"
work_area = "answer"

[check]
type = "answer"
match = "number"
expected = "3"
hint = "work out each due date first. A finding due today is still on time; one due yesterday isn't."
+++
# Fix deadlines

## Concept

Larkspur's policy gives each finding a **fix deadline** by severity, counted in days from the day it was found:

| Severity | Days to fix |
|---|---|
| critical | 7 |
| high | 30 |
| medium | 90 |
| low | 180 |

A critical found on 3 March is due on 10 March. On 10 March it's still on time; from 11 March it's **overdue**.

In SQL, dates are text and can't be subtracted, but `julianday()` turns a date into a day number, and those subtract:

```sql
SELECT julianday('2026-03-10')
  - julianday('2026-03-06');
-- 4.0: four days left
```

A check must give the same answer every day, so Larkspur's data keeps today's date in a one-row table, `today(day)`, rather than reading the clock. `CROSS JOIN today AS t` puts `t.day` on every row.

## Example

A school's policy gives high findings 30 days. One found on 2 October is due on 1 November: on 1 November it's still on time, and from 2 November it's overdue.

## Try it

Today is 3 November 2026. The depot office PCs' open findings, from their own monthly scan:

```
id     severity  found
D-201  critical  2026-10-27
D-202  critical  2026-10-26
D-203  high      2026-10-05
D-204  high      2026-09-20
D-205  medium    2026-08-01
D-206  medium    2026-08-10
```

How many of the six are overdue? Type a whole number, then press **Check**. Press **Reset** to clear your answer.

## Hint

Write each due date down before you compare. September has 30 days, and August and October 31.

## Check

The answer must be 3 (number match: 3, three, 3 findings, 3 overdue). The due dates: D-201 3 November (due today, so on time), D-202 2 November (one day overdue), D-203 4 November, D-204 20 October (overdue), D-205 30 October (overdue) and D-206 8 November. 4 fails: it counts D-201, which is due today. 2 fails: it misses D-202, one day over. 1, 5 and 6 fail.
