+++
key = "quarterly-access-audit"
work_area = "editor"
editable = ["audit.sql"]
project = true
builds_on = ["account-types", "more-access-models", "access-review-query", "fix-deadlines"]

[check]
type = "criteria"

[[check.items]]
name = "the right accounts and reasons"
[check.items.check]
type = "sql_rows"
seed = "../identity-seed.sql"
query = "audit.sql"
ordered = false
columns = ["name", "reason"]
expected = [
  ["admmtang", "leaver"],
  ["imarsh", "leaver"],
  ["jdean", "leaver"],
  ["lquill", "leaver"],
  ["svc-scan-old", "leaver"],
  ["pmoreau", "no owner"],
  ["svc-chatbot", "no owner"],
  ["vendor-scan", "no owner"],
  ["admalima", "admin not reviewed"],
  ["admhbrandt", "admin not reviewed"],
  ["admkmori", "admin not reviewed"],
  ["admnkovac", "standing admin"],
  ["svc-backup", "standing admin"],
]

[[check.items]]
name = "in priority order, then by account"
optional = true
[check.items.check]
type = "sql_rows"
seed = "../identity-seed.sql"
query = "audit.sql"
ordered = true
columns = ["name", "reason"]
expected = [
  ["admmtang", "leaver"],
  ["imarsh", "leaver"],
  ["jdean", "leaver"],
  ["lquill", "leaver"],
  ["svc-scan-old", "leaver"],
  ["pmoreau", "no owner"],
  ["svc-chatbot", "no owner"],
  ["vendor-scan", "no owner"],
  ["admalima", "admin not reviewed"],
  ["admhbrandt", "admin not reviewed"],
  ["admkmori", "admin not reviewed"],
  ["admnkovac", "standing admin"],
  ["svc-backup", "standing admin"],
]

[run]
sql = "audit.sql"
seed = "../identity-seed.sql"
+++
# Project: the quarterly access audit

## Concept

This is the chapter's project. There's no new idea in it. Each quarter Tom sends Margaret one list: every account that needs action, with the reason it was flagged, so that each owner knows what to fix first.

## Example

One step of it, on a dental practice's logins: the most recent review of each one.

```sql
SELECT l.name,
  MAX(c.checked_on) AS last
FROM logins AS l
LEFT JOIN checks AS c
  ON c.login = l.name
GROUP BY l.name;
```

Output:

```
  name      last
--------  ----------
desk-1    2026-06-30
nurse-4
xray-pc   2026-02-11
```

nurse-4 has never been checked. The practice's tables aren't in this lesson; press **Run** on Larkspur's in the Try it.

## Try it

Larkspur's tables: `today(day)`, `staff(id, name, left_on)`, `accounts(name, owner_id, privileged, active, jit)` and `reviews(account, reviewed_on)`, which has one row for each time an account was reviewed (an account can have several, or none).

In `audit.sql`, write one query with one row for each **active** account that needs action, and two columns, in this order and with these names: `name` (the account) and `reason`. The reason is the **first** of these that applies, in this priority order, written exactly as shown:

1. `leaver`: the owner has left (their `left_on` is before today's date in `today`);
2. `no owner`: no owner is recorded, or the owner id matches nobody in `staff`;
3. `admin not reviewed`: the account is privileged and has no review within 90 days. A review counts when it's on or after the day 90 days before today, so one exactly 90 days ago still counts (`julianday()`, as in **Fix deadlines**);
4. `standing admin`: the account is privileged and its `jit` is 0, so its admin rights are always on.

An account is **privileged** when its `privileged` is 1: that column is the only thing that decides it. Leave out accounts none of the four fits. One account can fit several reasons; it still gets one row, with the first.

**Stretch goal:** sort in the priority order above (every `leaver` first, then `no owner`, and so on), and by `name` within each reason. `ORDER BY` takes any expression, a `CASE` included. It's optional, and the project passes without it.

Press **Run** to see your result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If an admin account with no reviews at all is missing, look at what `MAX` gives for it and what a comparison does with that. If an account appears twice, think about what joining an account to its several reviews does to the row count.

## Check

Two named goals; both run the query in `audit.sql` on Larkspur's data, and the columns must be named `name` and `reason`, in that order.

- **the right accounts and reasons:** 13 rows in any order: `leaver` for admmtang (Michael Tang's admin account, still active; it's also privileged, standing and unreviewed, and `leaver` comes first), imarsh, jdean, lquill and svc-scan-old; `no owner` for pmoreau (owner id 123, nobody in `staff`), svc-chatbot and vendor-scan (also privileged, standing and never reviewed); `admin not reviewed` for admalima (last reviewed in March, and standing too), admhbrandt (never reviewed) and admkmori (last reviewed 4 August, 91 days ago); `standing admin` for admnkovac and svc-backup. admbtasker, reviewed exactly 90 days ago on 5 August, isn't listed. A `LEFT JOIN` to `staff` and to `reviews`, `GROUP BY` the account, a `CASE` using `MAX(reviewed_on)` with an `IS NULL` test, and `HAVING reason IS NOT NULL` passes; so does a `LEFT JOIN` to only the reviews within the window, with `DISTINCT`.
- **in priority order, then by account** (stretch): the same rows in the order above.

Typical mistakes and what they give: an inner join to `staff` drops the three `no owner` rows; `left_on <= today` adds tnakamura, whose last day is today; testing `left_on IS NOT NULL` adds rkaur too; leaving out `active` adds disabled accounts (mtang, lfarrell and others); counting a review exactly 90 days ago as too old adds admbtasker; no `IS NULL` test drops admhbrandt; `MIN` instead of `MAX` adds admswhitlock and turns admnkovac into `admin not reviewed`; no `GROUP BY` (or no `DISTINCT` on the window join) lists some accounts twice; and a `CASE` in another order gives some accounts the wrong reason (admmtang `standing admin`, vendor-scan `admin not reviewed`, admalima `standing admin`). For the stretch, sorting by `reason` as text or by `name` alone fails, and so does sorting the window join by priority with no tie-break. With `GROUP BY`, SQLite may already give name order within each reason, but don't rely on it: add `name`.

It draws on: Account types, More access models, Query for orphaned accounts and Fix deadlines.
