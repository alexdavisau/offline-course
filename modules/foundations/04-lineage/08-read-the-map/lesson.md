+++
key = "read-the-map"
work_area = "answer"
project = true
builds_on = ["trust-flags", "upstream-downstream", "transformations", "impact-analysis", "root-cause", "lineage-gaps"]

[check]
type = "answers"

[[check.items]]
label = "Assets downstream of daily_sales"
match = "number"
expected = "3"
hint = "follow every arrow forward from daily_sales, down both branches. Only count what the arrows reach."

[[check.items]]
label = "Reports that stop if daily_sales is retired"
match = "regex"
expected = '''(?i)\s*([`"']?weekly[\s_-]?report[`"']?\s*(,\s*and|,|;|/|&|\+|and)?\s*[`"']?reorder[\s_-]?dash(board)?[`"']?|[`"']?reorder[\s_-]?dash(board)?[`"']?\s*(,\s*and|,|;|/|&|\+|and)?\s*[`"']?weekly[\s_-]?report[`"']?)'''
hint = "name every report you reach by following arrows forward from daily_sales, and no others."

[[check.items]]
label = "Owner of reorder_dash"
match = "regex"
expected = '''(?i)(ben(\s+ito)?|(mr\.?\s+)?ito)(\s*(,|\(|-|–)\s*(the\s+)?barista\s*\)?)?'''
hint = "the owners are in the list of reports."

[[check.items]]
label = "Asset that first went wrong"
match = "regex"
expected = '''(?i)(the\s+)?[`"']?stock[\s_-]?view[`"']?(\s+(table|view))?'''
hint = "step upstream from reorder_dash until you reach an asset that is right. The one just after it is the culprit."

[[check.items]]
label = "Kind of step into stock_view"
match = "regex"
expected = '''(?i)(an?\s+)?filter(ing|ed)?(\s+step)?'''
hint = "it keeps some rows and drops others. Which of the four kinds of step does that?"

[[check.items]]
label = "Does the map warn budget_sheet's user? (yes or no)"
match = "regex"
expected = '''(?i)(n|no(pe)?)(\s*[,;:–.-]?\s*((it\s+|that\s+|the\s+map\s+|impact\s+analysis\s+)?(does\s*n[o'’]?t|does\s+not|would\s*n[o'’]?t|would\s+not|won[’']?t|will\s+not|is\s*n[o'’]?t|is\s+not)(\s+(prove|proves|show|shows|mean|means|warn|warns|tell|tells|that|it|them|him|her|anyone|anything|so|at|all|the|user|person|ben|ops_summary|depends|depend|on|only|nothing|but|pack_view|budget_sheet|budget|sheet|its|their|owner|about|that's|true)){0,10}|it\s+proves\s+nothing|there(\s+is|['’]s)\s+no\s+arrow(\s+(from\s+daily_sales\s+)?(to|into)\s+(it|budget_sheet))?|not\s+(necessarily|at\s+all|always)|there\s+(could|may|might)\s+be\s+(others|more|other\s+(dependencies|sources|inputs|steps))))?|not\s+(necessarily|at\s+all)'''
hint = "is there an arrow from daily_sales to budget_sheet?"

[[check.items]]
label = "Stretch: report fed by a deprecated table"
match = "regex"
expected = '''(?i)(the\s+)?[`"']?margin[\s_-]?report[`"']?'''
optional = true
hint = "look for the table marked deprecated, then follow its arrow."
+++
# Project: read the café's sales map

## Concept

This is the chapter's project. There's no new idea in it. You'll read a second café lineage map, for its sales and stock, and use it the way you would before a change and after a fault: count what's downstream, list who to warn, trace a wrong number back to its cause, and spot what the map can't see.

## Example

A bike-hire scheme's map:

```
trips -> trips_by_day
trips_by_day -> weekly_report
```

`weekly_report` is a report.

One box filled in:

| Box | Answer |
|---|---|
| Reports that stop if trips_by_day is retired | weekly_report |

## Try it

The café's sales map. Tap the image to enlarge it; the same map is written out below it.

![The café's sales map; the same arrows are listed below it.](assets/cafe-lineage-sales.png)

```
till_sales -> sales_clean
sales_clean -> daily_sales
daily_sales -> weekly_report
daily_sales -> stock_view
stock_view -> reorder_dash
sales_2019_backup -> margin_report
```

The reports are `weekly_report`, `reorder_dash` and `margin_report`.

`sales_2019_backup` is flagged **deprecated**. And one step isn't on the map at all: each Friday, Ben copies figures from `daily_sales` into `budget_sheet`, a spreadsheet, by hand.

The reports and their owners:

| Report | Owner |
|---|---|
| `weekly_report` | Ana Costa, café manager |
| `reorder_dash` | Ben Ito, barista, who orders the stock with it |
| `margin_report` | the Finance team |

A fault: `reorder_dash` shows half the sales it should. `stock_view` shows half too. `daily_sales` is right. The step into `stock_view` keeps only the morning shift's sales.

Fill in the boxes:

- **Assets downstream of daily_sales:** a whole number, counting what the arrows reach.
- **Reports that stop if daily_sales is retired:** the report names, in any order.
- **Owner of reorder_dash:** a person's name.
- **Asset that first went wrong:** an asset's name.
- **Kind of step into stock_view:** filter, join, calculate or aggregate.
- **Does the map warn budget_sheet's user?** If `daily_sales` were retired, would impact analysis from the map warn the person who fills in `budget_sheet`? Yes or no.

**Stretch goal:** which report is fed by a deprecated table? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Write out the arrows from `daily_sales` on paper first, branch by branch. Everything else follows from that list.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals:

- the number 3: weekly_report, stock_view and reorder_dash. 4 (budget_sheet counted), 2 (reports only) and 5 fail;
- weekly_report and reorder_dash, in either order, with or without commas, "and" or backticks (also weekly report, reorder dash). Either alone, or with margin_report or budget_sheet added, fails;
- Ben Ito (also Ben, Ito, "Ben Ito, barista"); Ana Costa and the Finance team fail;
- stock_view (also stock view); reorder_dash (where it was noticed) and daily_sales fail;
- filter (also a filter, filtering, filter step); aggregate, join and calculate fail;
- no (also n, nope, "no, it doesn't", "No, it wouldn't", "no it won't", "No, not necessarily", "No, there is no arrow"); yes, and hedges that say both ("no, it wouldn't but it might"), fail;
- stretch: margin_report (also margin report).

It draws on: Trust flags; Upstream and downstream; Each arrow does something; Impact analysis; Tracing the root cause; and Gaps in the map.
