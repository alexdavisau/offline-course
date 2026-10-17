+++
key = "upstream-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '(?i).*customers[\s_]*v1.*'
match = "regex"
hint = "start at board_pack_slide, see what feeds it, then see what feeds that."
+++
# Clue 1: Upstream

## Concept

**Question:** what feeds the board pack's feed, and what state is each of those objects in?

A **deprecated** object has been replaced and should no longer be used. It may still exist, and it may even still update, but its owner has said "use the new one instead". A data catalogue marks it with a badge.

In this chapter the queries have already been run for you. Each clue shows a query's output as a table, and you read it like a detective reads a statement.

## Example

A café's catalogue, as lineage with statuses:

- `till_export` (current) feeds `orders`
- `orders` (current) feeds `sales_summary`
- `menu_old` (**deprecated**) feeds `sales_summary`
- `sales_summary` (current) feeds `weekly_sales_slide`

Start at the slide: it's fed by `sales_summary`. Now look for what feeds `sales_summary`: it's fed by `orders` and by `menu_old`, which is **deprecated**. So the café's slide still depends on a deprecated table, two hops up.

## Try it

Bellbird's lineage, from the catalogue. Each line is one arrow, with the status of the object that does the feeding:

- `billing_accounts` (current) feeds `customers`
- `billing_accounts` (current) feeds `customers_v1`
- `customers_v1` (deprecated) feeds `hardship_letters_job`
- `customers_v1` (deprecated) feeds `board_pack_customers`
- `addresses` (current) feeds `board_pack_customers`
- `board_pack_customers` (current) feeds `board_pack_slide`

Follow the lineage upstream from `board_pack_slide`. Which **deprecated** table does the slide depend on?

Type its name in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

The slide's feed is `board_pack_customers`. Find the lines that end in it: two tables feed it.

## Check

The answer must be `customers_v1` (capitals, quotes and `customers v1` accepted). `board_pack_customers` (current, one hop) and `hardship_letters_job` (downstream of v1, not upstream of the slide) fail.
