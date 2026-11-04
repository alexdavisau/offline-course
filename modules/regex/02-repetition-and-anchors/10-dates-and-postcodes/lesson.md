+++
key = "dates-and-postcodes"
work_area = "editor"
editable = ["pattern.txt"]
project = true
builds_on = ["counted-repetition", "shorthand-classes", "anchors", "ranges", "character-classes"]

[check]
type = "criteria"

[[check.items]]
name = "valid records match"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["valid records match"]
timeout_secs = 15

[[check.items]]
name = "only ISO dates"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["only ISO dates"]
timeout_secs = 15

[[check.items]]
name = "months and days roughly in range"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["months and days roughly in range"]
timeout_secs = 15

[[check.items]]
name = "postcode exactly four digits"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["postcode exactly four digits"]
timeout_secs = 15

[[check.items]]
name = "nothing before or after"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["nothing before or after"]
timeout_secs = 15

[[check.items]]
name = "only the digits 0 to 9"
optional = true
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["only the digits 0 to 9"]
timeout_secs = 15
+++
# Project: dates and postcodes

## Concept

This project brings no new idea. It puts together what this chapter taught: counts, shortcuts and anchors, with classes and ranges from **Matching characters**, in one pattern that accepts every valid record and nothing else.

## Example

One step, on a sports club's data: its start times are two digits, a colon and two digits, with the first digit of each part kept roughly in range, and nothing else on the line.

```
^[0-2][0-9]:[0-5][0-9]$
```

| Text | Matches? |
| --- | --- |
| `09:30` | yes |
| `29:59` | yes: roughly in range, not exactly |
| `9:30` | no |
| `09:75` | no |
| `at 09:30` | no |

## Try it

Kenji Mori is checking Larkspur's delivery records before they're loaded. A valid record is an ISO date (year, month and day, as `2026-11-03`), one space, a 4-digit Australian postcode, and nothing else on the line: `2026-11-03 2000`. Write one pattern in `pattern.txt` that matches every valid record and rejects everything else.

| Goal | Samples |
| --- | --- |
| valid records match | `2026-11-03 2000`, `2025-01-31 0800`, and five hidden |
| only ISO dates | `03/11/2026 2000`, `2026-11-3 2000`, `26-11-03 2000`, `2026/11/03 2000` |
| months and days roughly in range | `2026-21-03 2000`, `2026-11-43 2000` |
| postcode exactly four digits | `2026-11-03 200`, `2026-11-03 20001`, `2026-11-03 2OOO` (letter O) |
| nothing before or after | `x2026-11-03 2000`, `2026-11-03 2000 extra` |

"Roughly in range" means a month starts with 0 or 1 and a day with 0 to 3. A pattern can't know that `2026-02-31` isn't a real date; that needs code.

Stretch goal: Kenji's records sometimes arrive from a system that writes Arabic-Indic digits. Make your pattern reject `٢٠٢٦-١١-٠٣ ٢٠٠٠` while `2026-11-03 2000` still matches.

Press **Check** to see which goals you've met. Press **Reset** to go back to the starting file.

## Hint

The check searches anywhere in the line, so a record with extra text at either end still contains a valid one: pin both ends.

## Check

Mode `find`, one goal per `goal` in `cases.toml`. Hidden valid records `2026-12-01 6000`, `2026-09-29 4000`, `2026-10-20 3000`, `2025-06-30 7000`, `2026-12-10 2600` (so October and days ending in 0 must match); hidden rejects `2026-11-03 2000 ` (a space at the end), `2026-11-03  2000` (two spaces), `2026-11-03T2000` and, for the stretch goal, the record with Arabic-Indic digits in only the year, only the month, only the day or only the postcode. The stretch goal needs `[0-9]` wherever a digit goes: `\d` lets those digits through. Draws on **Counting: {n} and {n,m}**, **Shortcuts: \d, \w and \s**, **Anchors: ^ and $**, **Ranges: [0-9] and [A-Z]** and **Writing a class**.
