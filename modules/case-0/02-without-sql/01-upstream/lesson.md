+++
key = "upstream-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '(?i).*customers[\s_]*v1.*'
match = "regex"
hint = "start at board_pack_slide in the downstream column, see what feeds it, then see what feeds that."
+++
# Clue 1: Upstream

## Concept

**Question:** what feeds the board pack's feed, and what state is each of those objects in?

A **deprecated** object has been replaced and should no longer be used. It may still exist, and it may even still update, but its owner has said "use the new one instead". A data catalogue marks it with a badge.

In this chapter the queries have already been run for you. Each clue shows a query's output as a table, and you read it like a detective reads a statement.

## Example

A café's catalogue, as lineage with statuses:

| upstream | upstream_status | downstream |
|---|---|---|
| till_export | current | orders |
| orders | current | sales_summary |
| menu_old | deprecated | sales_summary |
| sales_summary | current | weekly_sales_slide |

Start at the slide, in the `downstream` column: it's fed by `sales_summary`. Now find `sales_summary` in the `downstream` column: it's fed by `orders` and by `menu_old`, which is **deprecated**. So the café's slide still depends on a deprecated table, two hops up.

## Try it

Bellbird's lineage, from the catalogue. Each row is one arrow: `upstream` feeds `downstream`.

| upstream | upstream_status | downstream |
|---|---|---|
| billing_accounts | current | customers |
| billing_accounts | current | customers_v1 |
| customers_v1 | deprecated | hardship_letters_job |
| customers_v1 | deprecated | board_pack_customers |
| addresses | current | board_pack_customers |
| board_pack_customers | current | board_pack_slide |

Follow the lineage upstream from `board_pack_slide`. Which **deprecated** table does the slide depend on?

Type its name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Evidence

When you've answered, here is that table's catalogue page.

![Catalogue page for customers_v1, marked deprecated and replaced by customers, last refreshed at 1 am today, with an unanswered question from a junior analyst.](assets/catalogue-v1.png)

The page says: **customers_v1**, *Deprecated*, replaced by `customers`, last refreshed 12 Oct 2026 01:00 (healthy). Two comments:

> **Data engineer**, 31 Mar 2026, 16:05: "Deprecated: please move to customers. This table keeps refreshing for the hardship letters job until that job moves." (2 replies)
>
> **Junior analyst, Finance**, 18 Sep 2026, 10:42: "Is customers_v1 still OK for the board pack? It says deprecated, and the pack's total looks a lot higher than billing's. Happy to be told I'm wrong!" (No replies)

## Hint

The slide's feed is `board_pack_customers`. Find it in the `downstream` column: two tables feed it.

## Check

The answer must be `customers_v1` (capitals, quotes and `customers v1` accepted). `board_pack_customers` (current, one hop) and `hardship_letters_job` (downstream of v1, not upstream of the slide) fail.
