+++
key = "root-cause"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?[`"']?pack[\s_-]?view[`"']?(\s+(table|view))?'''
match = "regex"
hint = "find the last asset that is still right; the one built from it is the culprit."
+++
# Tracing the root cause

## Concept

**Root-cause tracing** is impact analysis in reverse. Start at the wrong number and step **upstream**, one asset at a time, checking each one.

The culprit is the **first** asset that is wrong: the one whose upstream neighbour is still right. The step that built it is where the fault is. (In Alation, **View Upstream Audit** lists an object's upstream objects.)

## Example

A gym's lineage is `door_scans -> visits -> monthly_visits_report`.

The report is wrong. `visits` is wrong in the same way. `door_scans` is right. So `visits` is the first wrong asset, and the step that built it from `door_scans` is at fault.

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

`board_pack` counts every customer twice. `pack_view` shows the same doubling. `orders_clean` is correct, and so is `orders_raw`.

Which asset first went wrong? Type its name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be pack_view (also accepted: `pack_view`, pack view, the pack_view table). board_pack (where it was noticed), orders_clean and orders_raw fail.
