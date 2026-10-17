+++
key = "empty-inbox-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*((mon|tues|wednes|thurs|fri|satur|sun)day,?\s+)?(2026[-/.]0?5[-/.]14|14[ /.-]0?5[ /.-]2026|14(th)?[\s-]+may(,?[\s-]+2026)?|may\s+14(th)?(,?\s+2026)?|may,?\s+2026)\s*[.!]*\s*'''
match = "regex"
hint = "find the failing monitor's notify_to address, then look that address up in the mailboxes table."
+++
# Clue 4: The alarm in an empty room

## What you found

Clue 3 found customers counted twice in the feed. This is where the extra rows came from: the `addresses` table, counted by `address_type`.

| address_type | rows |
|---|---|
| postal | 18 |
| supply | 48 |

The billing systems analyst commented on `addresses` on 1 July 2026: "addresses now holds postal addresses too. Filter on address_type = 'supply' for one row per customer." It has no replies.

## Concept

**Question:** a monitor checks every night that the feed has one row per customer. Where do its alerts go, and is anyone reading them?

A **monitor** is an automatic check on data that sends an **alert** when the check fails. An alert is only as good as its route. A monitor that fires into an inbox nobody reads is silent, and silence looks exactly like health.

## Example

A café's backup job has a monitor that emails the `ops` inbox when a backup fails. The mailboxes table says:

| address | status | last_opened |
|---|---|---|
| ops | monitored | 2026-10-12 |
| launch-2024 | no owner | 2024-11-30 |

The backup monitor's alerts go to `ops`, which was opened on **2026-10-12**: someone would see a failure.

## Try it

Bellbird's two monitors:

All of Bellbird's addresses end in `@bellbird.example`, so the tables below leave that part off.

| monitor | notify_to |
|---|---|
| bp_feed_one_row_per_customer | crm-migration |
| billing_accounts_fresh | data-alerts |

`bp_feed_one_row_per_customer` checks the board pack's feed; `billing_accounts_fresh` checks that billing refreshed overnight.

The run log for the last 30 nights:

- `billing_accounts_fresh`: **pass**, all 30 nights.
- `bp_feed_one_row_per_customer`: **fail**, all 30 nights.

The mailboxes:

| address | status | last_opened |
|---|---|---|
| data-alerts | monitored | 2026-10-12 |
| crm-migration | no owner | 2026-05-14 |
| finance-bi | monitored | 2026-10-12 |
| board-papers | monitored | 2026-10-09 |

What each inbox is for: `data-alerts` is the data platform's on-call roster; `crm-migration` belonged to the CRM migration project, which closed on 30 April 2026; `finance-bi` is the finance reporting team; `board-papers` is the board secretariat.

When did anyone last open the inbox that gets the **failing** monitor's alerts? Write the date as it appears in the table.

Type it in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Which monitor fails? Follow its `notify_to` address into the mailboxes table.

## Check

The answer must be 14 May 2026: `2026-05-14`, `2026/05/14`, `14/05/2026`, `14 May 2026`, `14-May-2026`, `Thursday 14 May 2026`, `May 14, 2026`, `14 May` and `May 2026` (no wrong date is in May) pass, ignoring capitals and a trailing full stop. `2026-10-12` (the healthy monitor's inbox) and `2026-07-01` (when the monitor last passed) fail.
