+++
key = "remediation-queue"
work_area = "editor"
editable = ["queue.sql"]
project = true
builds_on = ["asset-inventory", "triage-findings", "fix-deadlines"]

[check]
type = "criteria"

[[check.items]]
name = "the right findings and columns"
[check.items.check]
type = "sql_rows"
seed = "../assets-seed.sql"
query = "queue.sql"
ordered = false
columns = ["id", "owner", "severity", "days_left"]
expected = [
  [103, "Sam Whitlock", "high", -12],
  [112, "Sam Whitlock", "low", -6],
  [111, "NULL", "high", -4],
  [107, "Ana Lima", "medium", -4],
  [106, "Tom Ellery", "critical", 0],
  [110, "Nadia Kovac", "high", 1],
  [116, "Nadia Kovac", "critical", 2],
  [101, "Ana Lima", "critical", 3],
  [114, "Sam Whitlock", "critical", 3],
  [102, "Sam Whitlock", "high", 4],
  [104, "Ana Lima", "high", 6],
  [108, "Sam Whitlock", "medium", 7],
]

[[check.items]]
name = "most urgent first"
optional = true
[check.items.check]
type = "sql_rows"
seed = "../assets-seed.sql"
query = "queue.sql"
ordered = true
columns = ["id", "owner", "severity", "days_left"]
expected = [
  [103, "Sam Whitlock", "high", -12],
  [112, "Sam Whitlock", "low", -6],
  [111, "NULL", "high", -4],
  [107, "Ana Lima", "medium", -4],
  [106, "Tom Ellery", "critical", 0],
  [110, "Nadia Kovac", "high", 1],
  [116, "Nadia Kovac", "critical", 2],
  [101, "Ana Lima", "critical", 3],
  [114, "Sam Whitlock", "critical", 3],
  [102, "Sam Whitlock", "high", 4],
  [104, "Ana Lima", "high", 6],
  [108, "Sam Whitlock", "medium", 7],
]

[run]
sql = "queue.sql"
seed = "../assets-seed.sql"
+++
# Project: the remediation queue

## Concept

This is the chapter's project. There's no new idea in it. Every Tuesday Tom sends the asset owners the **remediation queue**: what's past its fix deadline and what falls due this week, each with the person who answers for it.

## Example

One step of it, on a bakery's findings: the days each one is allowed, from its level.

```sql
SELECT id,
  CASE level
    WHEN 'high' THEN 14
    ELSE 60
  END AS allowed
FROM issues;
```

Output:

```
id   allowed
---  -------
B-1       14
B-2       60
B-3       14
```

The bakery's table isn't in this lesson; press **Run** on Larkspur's in the Try it.

## Try it

Larkspur's tables: `today(day)`, `staff(id, name, left_on)`, `assets(tag, …, owner_id)` and `findings(id, asset_tag, cvss, severity, found_on, status)`. An asset's owner is the `staff` row whose `id` is its `owner_id`.

In `queue.sql`, write one query listing every **open** finding that is past its fix deadline or due within the next 7 days, with these columns, in this order and with these names:

1. `id`;
2. `owner`: the name of the person who owns the finding's asset;
3. `severity`;
4. `days_left`: whole days from today's date in `today` to the fix deadline, which is the found date plus the days **Fix deadlines** gives its severity (critical 7, high 30, medium 90, low 180). It's 0 when the finding is due today and negative once it's overdue.

"Due within the next 7 days" means a `days_left` from 0 to 7, the 7th day included; "past its deadline" means below 0. A `days_left` of `4.0` is fine.

**Stretch goal:** most urgent first: fewest days left first, and when two findings have the same days left, the one with the higher CVSS first. It's optional, and the project passes without it.

Press **Run** to see your result, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

If one finding is missing, think about an asset nobody has been recorded as owning: does your join keep it? If a finding due in exactly 7 days is missing, look at the boundary.

## Check

Two named goals; both run the query in `queue.sql` on Larkspur's data, and the column names must be `id`, `owner`, `severity` and `days_left`, in that order.

- **the right findings and columns:** 12 rows in any order: 103 (Sam Whitlock, high, −12), 112 (low, −6), 111 (no owner, high, −4: PRN-GEE-2, the label printer, has no owner recorded, so `owner` is NULL), 107 (Ana Lima, medium, −4), 106 (Tom Ellery, critical, 0: due today), 110 (Nadia Kovac, 1), 116 (Nadia Kovac, 2), 101 (Ana Lima, 3), 114 (Sam Whitlock, 3), 102 (4), 104 (6) and 108 (Sam Whitlock, medium, 7: the 7th day). A `LEFT JOIN staff` on `owner_id`, `CROSS JOIN today`, a `CASE` on `severity` for 7, 30, 90 and 180 days, `julianday(found_on) + days - julianday(t.day)` and `status = 'open'` pass, with the window as `days_left <= 7` (repeat the expression, or use the alias). `date(found_on, '+7 days')` with `julianday` round it passes too. Typical mistakes: an inner join drops 111; `< 7` drops 108; no `status` test adds the closed 105, 115, 120 and 121; a `CASE` with no low branch drops 112; `date('now')` or `julianday('now')` instead of `today` gives other numbers on every day but 3 November 2026; leaving out the window adds 109, 113, 117, 118 and 119; and subtracting the other way round flips every sign.
- **most urgent first** (stretch): the same rows in the order above, sorted by `days_left`, then `cvss` descending. Sorting by `days_left` alone puts 107 before 111 (both −4); descending, or by `cvss` alone, fails too.

It draws on: Query the inventory, Triage findings in SQL and Fix deadlines.
