+++
key = "empty-inbox-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)\s*(2026-05-14|14[ /.-]0?5[ /.-]2026|14(th)? may,? 2026|may 14(th)?,? 2026|14(th)? may|may 14(th)?)\s*'
match = "regex"
hint = "find the failing monitor's notify_to address, then look that address up in the mailboxes table."
+++
# Clue 4: The alarm in an empty room

## Concept

**Question:** a monitor checks every night that the feed has one row per customer. Where do its alerts go, and is anyone reading them?

A **monitor** is an automatic check on data that sends an **alert** when the check fails. An alert is only as good as its route. A monitor that fires into an inbox nobody reads is silent, and silence looks exactly like health.

## Example

A café's backup job has a monitor that emails `ops@cafe.example` when a backup fails. The mailboxes table says:

| address | status | last_opened |
|---|---|---|
| ops@cafe.example | monitored | 2026-10-12 |
| launch-2024@cafe.example | no owner | 2024-11-30 |

The backup monitor's alerts go to `ops@cafe.example`, which was opened on **2026-10-12**: someone would see a failure.

## Try it

Bellbird's two monitors:

| name | target | notify_to | last_passed_on |
|---|---|---|---|
| bp_feed_one_row_per_customer | board_pack_customers | crm-migration@bellbird.example | 2026-07-01 |
| billing_accounts_fresh | billing_accounts | data-alerts@bellbird.example | 2026-10-12 |

The run log for the last 30 nights:

| monitor | result | nights |
|---|---|---|
| billing_accounts_fresh | pass | 30 |
| bp_feed_one_row_per_customer | fail | 30 |

The mailboxes:

| address | purpose | status | last_opened | readers |
|---|---|---|---|---|
| data-alerts@bellbird.example | Data platform alerts (on-call roster) | monitored | 2026-10-12 | 3 |
| crm-migration@bellbird.example | CRM migration project (closed 30 Apr 2026) | no owner | 2026-05-14 | 0 |
| finance-bi@bellbird.example | Finance reporting team | monitored | 2026-10-12 | 4 |
| board-papers@bellbird.example | Board secretariat | monitored | 2026-10-09 | 2 |

When did anyone last open the inbox that gets the **failing** monitor's alerts? Write the date as it appears in the table.

Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Going further

Once you've answered, here's that inbox.

![An inbox for the closed CRM migration project, with 103 unread messages; the newest is a nightly monitor failure about 18 customer IDs appearing more than once.](assets/monitor-inbox.png)

The inbox `crm-migration@bellbird.example`: **103 unread**, last opened 14 May 2026. Every night at 02:00 the same message arrives from `dq-monitor@bellbird.example`: "[FAIL] bp_feed_one_row_per_customer: 18 customer_ids appear more than once in board_pack_customers". The run log keeps only 30 nights, but the monitor last passed on 1 July: it has failed every night since.

## Hint

Which monitor fails? Follow its `notify_to` address into the mailboxes table.

## Check

The answer must be 14 May 2026: `2026-05-14`, `14/05/2026`, `14 May 2026`, `May 14, 2026` and `14 May` pass, ignoring capitals. `2026-10-12` (the healthy monitor's inbox) and `2026-07-01` (when the monitor last passed) fail.
