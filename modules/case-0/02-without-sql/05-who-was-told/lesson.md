+++
key = "who-was-told-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*(0(\.0+)?|zero|none|nobody|no[\s-]?one|neither)(\s+of\s+them)?(\s+(owners?|people))?\s*'''
match = "regex"
hint = "compare the subscriber_role column with the two owners, name by name."
+++
# Clue 5: Who was told

## What you found

Clue 4 found where the failing monitor's alerts go. Here is that inbox.

![An inbox for the closed CRM migration project, with 103 unread messages; the newest is a nightly monitor failure about 18 customer IDs appearing more than once.](assets/monitor-inbox.png)

Tap the image to enlarge it. The inbox `crm-migration@bellbird.example`: **103 unread**, last opened 14 May 2026. Every night at 02:00 the same message arrives from `dq-monitor@bellbird.example`: "[FAIL] bp_feed_one_row_per_customer: 18 customer_ids appear more than once in board_pack_customers". The run log keeps only 30 nights, but the monitor last passed on 1 July: it has failed every night since.

## Concept

**Question:** both tables under the board pack changed this year, and both changes were announced. Who heard about them?

Warnings reach only the people who are listening. A **comment** on a catalogue page is seen by people who watch that page. A **change notice** is an email about a change to an object, and it goes only to that object's **subscribers**: the people who signed up for its notices. If a report's owner isn't subscribed to the tables under it, they never hear about changes to them.

## Example

A café changes its `menu` table and sends a change notice. Its subscribers:

| object_name | subscriber_role |
|---|---|
| menu | Chef |
| menu | Manager |

The specials board, which reads `menu`, is owned by the Manager. The Manager is on the list, so **1** of the board's owners heard about the change.

## Try it

The two change notices, and everyone who received them:

| object_name | sent_on | subscriber_role |
|---|---|---|
| customers_v1 | 2026-03-31 | Customer operations lead |
| customers_v1 | 2026-03-31 | Data engineer |
| addresses | 2026-07-01 | Billing systems analyst |
| addresses | 2026-07-01 | Data engineer |

The notices said: for `customers_v1`, "Deprecated: use customers. Still refreshed for the hardship letters job; status is no longer maintained." For `addresses`, "Now holds postal addresses as well as supply addresses. New column: address_type."

The catalogue says who owns the board pack:

| name | steward_role |
|---|---|
| board_pack_customers | Reporting analyst |
| board_pack_slide | Finance reporting lead |

How many of the board pack's two owners received either notice?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Evidence

Comments nobody has answered:

> **addresses** · 2026-07-01 09:30 · Billing systems analyst
>
> addresses now holds postal addresses too. Filter on address_type = 'supply' for one row per customer.

> **customers_v1** · 2026-09-18 10:42 · Junior analyst, Finance
>
> Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!

## Hint

Look for "Reporting analyst" and "Finance reporting lead" in the `subscriber_role` column.

## Check

The answer must be 0: `0` (or `0.0`), `zero`, `none`, `nobody`, `no one`, `neither`, optionally followed by `of them` and/or `owners`, with a trailing full stop or `!` allowed, any capitals (`Nobody.`, `none of them`, `0 owners` pass). Neither the Reporting analyst nor the Finance reporting lead is subscribed. 1 and 2 fail.
