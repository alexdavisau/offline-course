+++
key = "csv-summary"
revision = 1
work_area = "editor"
editable = ["report.sh", "shipments.csv", "backup.sh"]
project = true
builds_on = ["grep-anchors", "tr", "sed-substitute", "what-is-awk", "awk-fields", "awk-filter", "awk-sums", "when-to-use-python"]

[check]
type = "criteria"

[[check.items]]
name = "shipments counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" counted"]
timeout_secs = 10

[[check.items]]
name = "category names cleaned"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" cleaned"]
timeout_secs = 10

[[check.items]]
name = "totals per category, in name order"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" totals"]
timeout_secs = 10

[[check.items]]
name = "heaviest shipment named"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" heaviest"]
timeout_secs = 10

[[check.items]]
name = "expensive shipments counted"
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" over"]
timeout_secs = 10

[[check.items]]
name = "average per category in dollars"
optional = true
[check.items.check]
type = "command"
run = ["sh", "-c", "exec sh \"$LESSON_DIR/check.sh\" average"]
timeout_secs = 10

[run]
cmd = ["sh", "-c", "exec bash \"$WORK_DIR/report.sh\" shipments.csv"]
+++
# Project: the shipments report

## Concept

This is the chapter's project. There's no new idea in it: you'll clean a column with `tr`, and count, total, compare and pick out fields with `awk`, inside a script that takes the file as its argument.

Kenji Mori sends Tom a CSV of each month's shipments, and Tom wants one command for the ops kit that sums it up, next to `backup.sh` from the last chapter. People type the categories by hand, so the same one turns up as `Cold chain`, `cold-chain` and `COLD CHAIN`, and must be counted as one.

No field in these files holds a comma, so `-F,` is safe here (the limit from the lesson on when to use Python).

## Example

One step of the pattern, for a different job: how many different cakes a bakery's CSV (`id,cake,serves`) holds.

```
$ awk -F, 'NR > 1 { print $2 }' cakes.csv | sort -u | wc -l
5
```

Your prompt and paths will look different.

## Try it

Your work folder holds Kenji's `shipments.csv`, with the header `id,depot,category,weight_kg,cost_cents` and one shipment per line, and Tom's `backup.sh`. Write `report.sh` so that `bash report.sh FILE` prints, for the CSV named by its argument:

```
Shipments: N
CATEGORY TOTAL
…
Heaviest: ID (N kg)
Over $500: N
```

1. `Shipments:` the number of shipments (the header isn't one);
2. one line per category: its name in lower case with spaces made hyphens (`cold-chain`), a space, and the total of its `cost_cents`, the lines in name order;
3. `Heaviest:` the id and weight of the shipment with the largest `weight_kg`;
4. `Over $500:` how many shipments cost more than 50000 cents.

Print nothing else (apart from the stretch's lines).

Stretch: add a line `AVG CATEGORY DOLLARS` for each category, its average cost in dollars with two decimal places, such as `AVG general 123.45`. awk's `printf "%.2f", x` prints a number that way.

**Run** runs `bash report.sh shipments.csv`. Press **Check** at any point: each goal ticks off on its own. Press **Reset** to go back to the starting files.

## Hint

If the `Over` line reads `Over 00:`, or bash stops with an error about `$5`, the shell took `$5` in double quotes as an argument: put that text in single quotes, or write `\$500`.

## Check

Five goals and a stretch, each checked on its own. Each goal runs a copy of `report.sh` with `bash`, once on `shipments.csv` and once on another month's file, `shipments-b.csv`, that the check brings with it: different shipments, counts, categories and spellings. So typed-in lines, and a script that knows this month's category names, fail.

- **shipments counted:** the `Shipments:` line, header not counted.
- **category names cleaned:** every category appears once, in lower case with hyphens.
- **totals per category, in name order:** the category lines, each with its total `cost_cents`, sorted by name.
- **heaviest shipment named:** the `Heaviest:` line, with weights compared as numbers.
- **expensive shipments counted:** the `Over $500:` line counts `cost_cents` above 50000; shipments of exactly 50000 aren't counted, and nor is the header line.
- **average per category in dollars (stretch):** one `AVG` line per category, in any order.

Runs of spaces count as one, so a Mac's padded `wc` passes. Every line that doesn't start `Shipments:`, `Heaviest:`, `Over` or `AVG` counts as a category line.

It draws on: ^ and $: start and end of a line; tr: swapping characters; sed: replacing text; awk: lines into fields; awk: printing fields; awk: choosing lines by a condition; awk: counts and totals per group; and When to stop and use Python.
