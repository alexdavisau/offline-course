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

A bike-hire station, S1, has 12 docks. Four trips started there.

![Station S1, with 12 docks, joined to its four trips gives four rows that each show 12, so the docks add up to 48.](assets/fan-out.png)

Join `stations` to `trips`, and S1's row fans out into four:

| station | docks | trip |
|---|---|---|
| S1 | 12 | T1 |
| S1 | 12 | T2 |
| S1 | 12 | T3 |
| S1 | 12 | T4 |

Add up `docks` and S1 shows **48**, not 12. The station didn't grow; the join repeated it.

## Try it

In the café's sample, order 7001 has a `total` of $20.00, and it has 3 lines in `order_items`.

Join `orders` to `order_items` on `order_id`, then add up the `total` column for order 7001's rows only. What amount does it show? Type the dollar amount.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be 60 (also accepted: $60, 60.00, $60.00, 60 dollars, sixty). 20 (the true total), 3 (the lines) and 23 fail.
