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

## What you found

Clue 1 led to `customers_v1`, a deprecated table still feeding the board pack. Here is its catalogue page.

![Catalogue page for customers_v1, marked deprecated and replaced by customers, last refreshed at 1 am today, with an unanswered question from a junior analyst.](assets/catalogue-v1.png)

Tap the image to enlarge it. The page says: **customers_v1**, *Deprecated*, replaced by `customers`, last refreshed 12 Oct 2026 01:00 (healthy). Two comments:

> **Data engineer**, 31 Mar 2026, 16:05: "Deprecated: please move to customers. This table keeps refreshing for the hardship letters job until that job moves." (2 replies)
>
> **Junior analyst, Finance**, 18 Sep 2026, 10:42: "Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!" (No replies)

## Concept

**Question:** which customers does `customers_v1` still call active, although billing has closed them?

**Fresh is not the same as right.** A table can refresh every night and still carry a column that nobody keeps up to date any more. `last_refreshed` tells you when the table was last loaded. It doesn't tell you whether every column in it is still maintained.

## Example

A gym's old member table, `members_v1`, refreshed at 1 am today, next to the current list:

| member | cancelled | current | v1 |
|---|---|---|---|
| Ana | 2025-11-02 | cancelled | cancelled |
| Bo | 2026-06-10 | cancelled | active |
| Cy | (none) | active | active |

`members_v1` was fresh this morning, yet it still calls Bo active. The two tables disagree on **1** member.

## Try it

The catalogue says `customers_v1` was **deprecated on 2026-03-31** and **last refreshed 2026-10-12 01:00**, last night.

Here is every account that billing (`customers`, the current list) says is **closed**, with what `customers_v1` says about the same customer:

| id | name | closed_on | v1_status |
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

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

Then look at the dates: what do those customers have in common?

## Hint

Billing has closed every account in this table. Does `customers_v1` agree about all of them?

## Check

The answer must be the number 5 (1004, 1012, 1026, 1038 and 1045, all closed after 31 March). 8 (every closed account) and 3 (the ones v1 knows about) fail.
