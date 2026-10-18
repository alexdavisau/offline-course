+++
key = "what-is-lineage"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?[`"']?orders[\s_-]?raw[`"']?(\s+table)?'''
match = "regex"
hint = "follow the arrows back from board_pack as far as they go."
+++
# What lineage is

## Concept

**Lineage** is the recorded route that data takes: where it started, what it passed through, and what it feeds.

It's drawn as a map of arrows. Each arrow points from a source to something built from it. Follow the arrows backwards and you reach where the data began; follow them forwards and you reach everything that uses it. (In Alation, an object's lineage is drawn as a *lineage chart*.)

## Example

A gym's lineage:

```
door_scans -> visits
visits -> monthly_visits_report
```

The door scanner's table, `door_scans`, is where the data began. `visits` is built from it, and the monthly report is built from `visits`.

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

Which asset is the original source of `board_pack`? Type its name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be orders_raw (also accepted: `orders_raw`, orders raw, orders-raw, the orders_raw table). board_pack, pack_view and orders_clean fail.
