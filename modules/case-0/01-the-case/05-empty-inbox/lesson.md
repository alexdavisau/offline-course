+++
key = "empty-inbox"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "command"
run = ["sh", "-c", "exec python3 \"$MODULE_DIR/_lib/casecheck.py\" rows empty-inbox"]
timeout_secs = 15

[run]
cmd = ["sh", "-c", "exec sqlite3 -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < query.sql"]
+++
# Clue 4: The alarm in an empty room

## Concept

**Question:** a monitor checks every night that the feed has one row per customer. Where do its alerts go, and is anyone reading them?

A **monitor** is an automatic check on data that sends an **alert** when the check fails. An alert is only as good as its route. A monitor that fires into an inbox nobody reads is silent, and silence looks exactly like health.

**Reading the query.** The starter joins three tables: `monitors` (what each monitor checks, and `notify_to`, where its alerts go), `mailboxes` (each inbox's `status` and when it was `last_opened`) and `monitor_runs` (one row per night per monitor, with `result` `'pass'` or `'fail'`). `GROUP BY` puts the rows into groups, here one per inbox, so `COUNT` can count each group's runs.

## Example

Which inboxes have someone reading them?

```sql
SELECT address, status, last_opened
FROM mailboxes
WHERE status = 'monitored';
```

Output:

```
           address              status    last_opened
-----------------------------  ---------  -----------
data-alerts@bellbird.example   monitored  2026-10-12
finance-bi@bellbird.example    monitored  2026-10-12
board-papers@bellbird.example  monitored  2026-10-09
```

Three inboxes, all opened in the last few days.

## Try it

Press **Run** on the starter in `query.sql`. It shows the monitor that's working: its 30 runs passed, and its alerts go to an inbox someone reads.

Change the query to look at the monitor that is **failing**. Keep the same four columns.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Going further

Once you've passed, here's that inbox.

![An inbox for the closed CRM migration project, with 103 unread messages; the newest is a nightly monitor failure about 18 customer IDs appearing more than once.](assets/monitor-inbox.png)

The inbox `crm-migration@bellbird.example`: **103 unread**, last opened 14 May 2026. Every night at 02:00 the same message arrives from `dq-monitor@bellbird.example`: "[FAIL] bp_feed_one_row_per_customer: 18 customer_ids appear more than once in board_pack_customers". The run log keeps only 30 nights, but `monitors.last_passed_on` says the monitor last passed on 1 July: it has failed every night since.

## Hint

The starter shows the monitor that's working. You're after the other one.

## Check

`casecheck.py rows empty-inbox` runs the query on a fresh seed. It passes exactly one row, `(crm-migration@bellbird.example, no owner, 2026-05-14, 30)`, in any column order. `r.result = 'fail'`, `<> 'pass'` and `m.name = 'bp_feed_one_row_per_customer'` pass. Nudges: the starter's healthy row, two rows (`WHERE` deleted), no rows (`'FAIL'` in capitals), and columns that aren't the starter's (found by their values).
