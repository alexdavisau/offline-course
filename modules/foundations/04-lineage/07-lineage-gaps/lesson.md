+++
key = "lineage-gaps"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(n|no(pe)?)(\s*[,;:–.-]?\s*((it\s+|that\s+|the\s+map\s+|impact\s+analysis\s+)?(does\s*n[o'’]?t|does\s+not|would\s*n[o'’]?t|would\s+not|won[’']?t|will\s+not|is\s*n[o'’]?t|is\s+not)(\s+(prove|proves|show|shows|mean|means|warn|warns|tell|tells|that|it|them|him|her|anyone|anything|so|at|all|the|user|person|ben|ops_summary|depends|depend|on|only|nothing|but|pack_view|budget_sheet|budget|sheet|its|their|owner|about|that's|true)){0,10}|it\s+proves\s+nothing|there(\s+is|['’]s)\s+no\s+arrow(\s+(from\s+daily_sales\s+)?(to|into)\s+(it|budget_sheet))?|not\s+(necessarily|at\s+all|always)|there\s+(could|may|might)\s+be\s+(others|more|other\s+(dependencies|sources|inputs|steps))))?|not\s+(necessarily|at\s+all)'''
match = "regex"
hint = "the map only knows about the steps it could read."
+++
# Gaps in the map

## Concept

Lineage maps are built by reading code and system logs. A step outside them, such as a spreadsheet, a copy made by hand or a script on someone's laptop, is invisible unless someone adds it to the map.

So **no arrow doesn't mean no dependency**. A map with gaps makes impact analysis understate the damage: the people downstream of a hidden step never hear about a change. (In Alation, a missing step can be added by hand: Alation calls this *creating lineage data manually*.)

## Example

At a gym, `class_fill_dash` has no arrows into it at all, yet its numbers match `bookings` every week. Someone copies the figures across by hand. The dashboard depends on `bookings`; the map just can't see it.

## Try it

The café's map:

```
orders_raw -> orders_clean
orders_clean -> pack_view
pack_view -> board_pack
pack_view -> ops_summary
orders_clean -> daily_dash
```

The reports are `board_pack`, `ops_summary` and `daily_dash`; the other three are tables.

Each week someone in the Finance team also pastes figures from a spreadsheet into `ops_summary`. That copy has no arrow on the map.

Does the missing arrow prove that `ops_summary` depends on nothing but `pack_view`? Answer yes or no.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be no (also accepted: n, nope, "no, it doesn't", "no it does not", "no, it proves nothing", "No, not necessarily", "no, there could be others", and the full sentence "No, it does not prove that ops_summary depends on nothing but pack_view"). Yes, "no idea", "not sure" and hedges that say both, such as "no it doesn't but it might", fail.
