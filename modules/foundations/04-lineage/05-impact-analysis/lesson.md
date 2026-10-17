+++
key = "impact-analysis"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "follow only the arrows out of pack_view."
+++
# Impact analysis

## Concept

**Impact analysis** asks: what breaks if this asset changes or goes away?

Follow the arrows downstream from the asset, list everything you reach, and note who owns each report. Then tell those owners **before** you act, not after their numbers go wrong. (In Alation, the downstream list is the *Impact Analysis* report.)

## Example

A gym's lineage:

```
door_scans -> visits
visits -> monthly_visits_report
visits -> class_fill_dash
```

Retire `visits`, and **2** reports stop: `monthly_visits_report` and `class_fill_dash`. Their two owners hear about it first.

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

The team plans to deprecate `pack_view`. How many reports on the café map stop working? Type a whole number.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (also accepted: two, 2 reports): board_pack and ops_summary. 3 (daily_dash counted, which doesn't depend on pack_view), 1 and 4 fail.
