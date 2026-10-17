+++
key = "fan-out"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(aud\s*)?\$?\s*60(\.0+)?(\s*(dollars|aud))?|sixty(\s+dollars)?'''
match = "regex"
hint = "the order total is copied onto every joined line. Add up what the joined rows show."
+++
# Fan-out: when a join repeats rows

## Concept

When one row matches many rows in a join, it appears **once for each match**. That's called **fan-out**.

Anything you add up from the "one" side is then counted that many times. This is the classic cause of a total that's too big: nothing is wrong with the data, but the sum ran at the wrong grain.

The fix is to add up at the right grain: total the "one" side on its own, before the join or instead of it.

## Example

A bike-hire station, S1, has 20 docks. Three trips started there.

![Station S1 with 20 docks joined to its three trips gives three rows, each still showing 20 docks, so adding up docks gives 60.](assets/fan-out.png)

Join `stations` to `trips`, and S1's row fans out into three:

| station | docks | trip |
|---|---|---|
| S1 | 20 | T1 |
| S1 | 20 | T2 |
| S1 | 20 | T3 |

Add up `docks` and S1 shows **60**, not 20. The station didn't grow; the join repeated it.

## Try it

In the café's sample, order 7001 has a `total` of $20.00, and it has 3 lines in `order_items`.

Join `orders` to `order_items` on `order_id`, then add up the `total` column for order 7001's rows only. What amount does it show? Type the dollar amount.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 60 (also accepted: $60, 60.00, $60.00, 60 dollars, sixty). 20 (the true total), 3 (the lines) and 23 fail.
