+++
key = "who-was-told"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../../_data/boardpack.sql"
query = "query.sql"
ordered = false
column_order = "any"
expected = [
  ["customers_v1", "2026-03-31", "Customer operations lead"],
  ["customers_v1", "2026-03-31", "Data engineer"],
  ["addresses", "2026-07-01", "Billing systems analyst"],
  ["addresses", "2026-07-01", "Data engineer"],
]

[run]
cmd = ["sh", "-c", "exec sqlite3 -init /dev/null -header -column -nullvalue NULL -cmd \".read '$MODULE_DIR/_data/boardpack.sql'\" < query.sql"]
+++
# Clue 5: Who was told

## What you found

Clue 4 found where the failing monitor's alerts go. Here is that inbox.

![An inbox for the closed CRM migration project, with 103 unread messages; the newest is a nightly monitor failure about 18 customer IDs appearing more than once.](assets/monitor-inbox.png)

Tap the image to enlarge it. The inbox `crm-migration@bellbird.example`: **103 unread**, last opened 14 May 2026. Every night at 02:00 the same message arrives from `dq-monitor@bellbird.example`: "[FAIL] bp_feed_one_row_per_customer: 18 customer_ids appear more than once in board_pack_customers". The run log keeps only 30 nights, but `monitors.last_passed_on` says the monitor last passed on 1 July: it has failed every night since.

## Concept

**Question:** both tables under the board pack changed this year, and both changes were announced. Who heard about them?

Warnings reach only the people who are listening. A **comment** on a catalogue page is seen by people who watch that page. A **change notice** is an email about a change to an object, and it goes only to that object's **subscribers**: the people who signed up for its notices. If a report's owner isn't subscribed to the tables under it, they never hear about changes to them.

**Reading the query.** `change_notices` has one row per notice. `subscriptions` has one row per object and subscriber. The starter joins them on `object_name`, so each notice comes back once for every person who received it. In a `WHERE`, `IN ('a', 'b')` keeps rows whose value is any one of the listed values.

## Example

Which comments has nobody answered?

```sql
SELECT object_name, posted_at, author_role, body
FROM catalog_comments
WHERE replies = 0;
```

Output (one block per row, because the comments are long):

> **addresses** · 2026-07-01 09:30 · Billing systems analyst
>
> addresses now holds postal addresses too. Filter on address_type = 'supply' for one row per customer.

> **customers_v1** · 2026-09-18 10:42 · Junior analyst, Finance
>
> Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!

Two warnings, both posted where someone could have seen them, and both unanswered.

## Try it

The starter in `query.sql` lists who received the notice about `customers_v1`. Press **Run** to see it.

The board pack's feed reads **two** tables (clue 1). Change the query so it covers both.

Then compare the list with the people who own the board pack: the catalogue says the slide's owner is the **Finance reporting lead**, and the feed's is the **Reporting analyst**.

Press **Run** to see the results, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The feed reads from two tables. Your query asks about one.

## Check

`sql_rows` on the seed, any row order and column order: the four (notice, date, subscriber) rows, two for `customers_v1` (Customer operations lead, Data engineer) and two for `addresses` (Billing systems analyst, Data engineer). `IN ('customers_v1', 'addresses')`, `… OR n.object_name = 'addresses'` and deleting the `WHERE` (there are only two notices) all pass. Only `'addresses'` returns 2 rows.
