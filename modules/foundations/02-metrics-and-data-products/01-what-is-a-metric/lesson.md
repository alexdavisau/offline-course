+++
key = "what-is-a-metric"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(aud\s*)?\$?\s*20\.50*(\s*(dollars|aud))?|twenty\s+(dollars\s+)?(and\s+)?fifty(\s+cents)?'''
match = "regex"
hint = "only orders placed inside this week count."
+++
# What a metric is

## Concept

A **metric** is a number the business watches: weekly sales, active members, late deliveries.

A metric only means something with its **recipe**:

- **what** you count or add up;
- **over which rows**;
- **for which period** of time.

Two people with the same recipe and the same data always get the same number. Two people with different recipes can both be careful and still disagree. (In Alation, a metric's recipe is written down as its *expression*.)

## Example

A gym's metric: "**Visits this week** = the number of rows in `visits` with a visit date from Monday to Sunday of this week."

This week there were 8 visits on Tuesday and 5 on Friday, and 6 last Sunday. Last Sunday is outside the week, so visits this week = 8 + 5 = **13**.

## Try it

The café's metric: "**Weekly sales** = add up `total` for the orders placed from Monday to Sunday of the week."

A sample of three orders:

| placed | total |
|---|---|
| Monday this week | 12.00 |
| Wednesday this week | 8.50 |
| Tuesday next week | 20.00 |

What is weekly sales for this week? Type the dollar amount.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 20.50 (also accepted: 20.5, $20.50, 20.50 dollars, twenty dollars fifty). 40.50 (all three), 12, 8.50 and 20 fail.
