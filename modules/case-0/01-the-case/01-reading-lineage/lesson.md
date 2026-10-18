+++
key = "reading-lineage"
work_area = "answer"

[check]
type = "answer"
expected = "5"
match = "number"
hint = "follow every arrow back to the start, not just the first hop."
+++
# Reading lineage

## The case

Bellbird Energy is a community energy retailer in regional NSW. On Friday 9 October 2026 its October board pack went out. On Monday morning, this email arrived.

![Email from the Chief Data Officer, Monday 12 October: the board pack says 63 active customers, billing says 40, and the board meets Thursday.](assets/brief-email.png)

> **From:** Chief Data Officer · **To:** Investigation team · Mon 12 Oct 2026, 08:10
>
> **Subject:** Board pack customer number: answer needed before Thursday
>
> The October board pack went out on Friday showing 63 active customers. Billing's account summary this morning says 40. The board meets on Thursday. Before then I need to know which number is right, why they differ and what we tell the board. Please don't guess: bring me the evidence.

Here are the two numbers.

![Board slide 4 showing 63 active customers, with bars for Central Coast 17, Hunter 16, Illawarra 14, Blue Mountains 13 and Sydney 3.](assets/board-slide.png)

Tap an image to enlarge it; the details are also written out below each one. The slide says **63** active customers: Central Coast 17, Hunter 16, Illawarra 14, Blue Mountains 13 and Sydney 3. Its footer reads "Source: board_pack_customers".

![Billing system account summary at 1 am on 12 October: 40 active accounts, 8 closed, 48 in total.](assets/billing-summary.png)

Billing, the system that sends the bills, says **40** active, 8 closed, 48 in total.

The case database is a sample from Bellbird's customer table, kept small so you can check every number yourself. The slide and the billing summary above were run on the same sample.

Your team's job: find which number is right, and why. Every clue is a question you answer with the data.

## Concept

**Lineage** is the chain that shows where a number comes from. Each link says "this feeds that": a table feeds a summary, and the summary feeds a slide.

- **Upstream** is towards the source, where the data starts.
- **Downstream** is towards the report, where people read it.
- One step along the chain is a **hop**.

A number depends on everything upstream of it, not just the object one hop away. So to trust a number, follow it upstream, hop by hop, until you reach the source, and look at the state of each link along the way.

## Example

A café's weekly sales slide:

```
weekly_sales_slide ← sales_summary
sales_summary ← orders
sales_summary ← menu
orders ← till_export
```

Read each arrow as "is fed by". The slide is fed by `sales_summary` (one hop). The summary is fed by `orders` and `menu` (two hops). `orders` is fed by `till_export` (three hops).

So the slide depends on **4** objects: one directly, and three indirectly.

## Try it

Predict the result. A rostering report:

```
staff_hours_slide ← hours_summary
hours_summary ← timesheets
hours_summary ← staff
timesheets ← clock_export
staff ← hr_extract
```

How many objects does `staff_hours_slide` depend on, directly or indirectly?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

Next, choose a way to work the clues: **with SQL** (the rest of this chapter) or **without SQL** (the next chapter). If you're in a session, your facilitator will tell you which; on your own, choose either. Both lead to the same accusation, then to the reveal in the last chapter. You only need one route, so the module's progress shows 8 of 14 when you've finished the case.

## Check

The answer must be the number 5: `hours_summary`, `timesheets`, `staff`, `clock_export` and `hr_extract`. Likely mistakes: 1 (direct only), 2 (the summary's inputs only), 6 (counting the slide itself).
