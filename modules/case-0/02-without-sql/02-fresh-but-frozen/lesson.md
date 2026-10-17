+++
key = "fresh-but-frozen-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "count only the rows where the two tables disagree."
+++
# Clue 2: Fresh but frozen

## Concept

**Question:** which customers does `customers_v1` still call active, although billing has closed them?

**Fresh is not the same as right.** A table can refresh every night and still carry a column that nobody keeps up to date any more. `last_refreshed` tells you when the table was last loaded. It doesn't tell you whether every column in it is still maintained.

## Example

A gym's old member table, `members_v1`, refreshed at 1 am today, next to the current list:

| member | cancelled_on | current list says | members_v1 says |
|---|---|---|---|
| Ana | 2025-11-02 | cancelled | cancelled |
| Bo | 2026-06-10 | cancelled | active |
| Cy | (none) | active | active |

`members_v1` was fresh this morning, yet it still calls Bo active. The two tables disagree on **1** member.

## Try it

The catalogue says `customers_v1` was **deprecated on 2026-03-31** and **last refreshed 2026-10-12 01:00**, last night.

Here is every account that billing (`customers`, the current list) says is **closed**, with what `customers_v1` says about the same customer:

| customer_id | name | closed_on | v1_status |
|---|---|---|---|
| 1004 | Marcus Webb | 2026-04-22 | active |
| 1007 | Samuel Okafor | 2026-01-20 | closed |
| 1012 | Oscar Bennett | 2026-05-30 | active |
| 1019 | Eleanor Price | 2026-02-14 | closed |
| 1026 | Jonah Fielding | 2026-07-15 | active |
| 1033 | Leila Nasser | 2026-03-09 | closed |
| 1038 | Tom Hennessy | 2026-08-19 | active |
| 1045 | Clara Schmidt | 2026-09-24 | active |

How many closed customers does `customers_v1` still call **active**?

Type the number in the answer box, then press **Check**. Press **Reset** to clear your answer.

Then look at the dates: what do those customers have in common?

## Hint

Count the rows whose `v1_status` is `active`. Billing has closed all eight.

## Check

The answer must be the number 5 (1004, 1012, 1026, 1038 and 1045, all closed after 31 March). 8 (every closed account) and 3 (the ones v1 knows about) fail.
