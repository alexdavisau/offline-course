+++
key = "upstream-downstream"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "follow every arrow forward from orders_clean, including both branches, and count what you reach."
+++
# Upstream and downstream

## Concept

**Upstream** means earlier: the things an asset is built from. **Downstream** means later: the things built from it, and the things built from those, all the way along.

An asset can feed several things, so the map branches. To count what's downstream, follow every arrow forward from the asset, down every branch, and count each asset you reach once. (Alation uses the same words: *upstream lineage* and *downstream lineage*.)

## Example

A gym's lineage:

```
door_scans -> visits
visits -> monthly_visits_report
visits -> class_fill_dash
```

Downstream of `visits` are **2** assets, the two reports. Upstream of it is 1: `door_scans`.

## Try it

The café's lineage map. Tap the image to enlarge it; the same map is written out below it.

![The café map: orders_raw feeds orders_clean; orders_clean feeds pack_view and daily_dash; pack_view feeds board_pack and ops_summary.](assets/cafe-lineage.png)

```
orders_raw -> orders_clean
orders_clean -> pack_view
pack_view -> board_pack
pack_view -> ops_summary
orders_clean -> daily_dash
```

The reports are `board_pack`, `ops_summary` and `daily_dash`; the other three are tables.

How many assets are downstream of `orders_clean`? Count every asset you reach by following arrows forward from it. Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 4 (also accepted: four, 4 assets): pack_view, board_pack, ops_summary and daily_dash. 3 (a branch missed), 5 (orders_raw counted, which is upstream), 2 and 1 fail.
