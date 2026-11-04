+++
key = "clean-phone-numbers"
work_area = "editor"
editable = ["rules.txt"]
project = true
builds_on = ["re-sub", "sed-extended", "what-are-flavours", "groups", "capture-groups", "anchors"]

[check]
type = "criteria"

[[check.items]]
name = "spaces, brackets and hyphens removed"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["spaces, brackets and hyphens removed"]
timeout_secs = 15

[[check.items]]
name = "a leading 0 becomes +61"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["a leading 0 becomes +61"]
timeout_secs = 15

[[check.items]]
name = "numbers already in +61 form unchanged"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["numbers already in +61 form unchanged"]
timeout_secs = 15

[[check.items]]
name = "works on a second column"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["works on a second column"]
timeout_secs = 15

[[check.items]]
name = "short numbers flagged"
optional = true
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["short numbers flagged"]
timeout_secs = 15
+++
# Project: clean a phone column

## Concept

This project brings no new idea. It puts together this chapter's rules, `PATTERN -> REPLACEMENT` applied in order, with classes, groups and anchors from earlier chapters, to clean a column of real-looking data in Python's flavour. The grep and sed lessons carried the same ideas into the terminal.

In `rules.txt` each line is one rule, and the rules run in order, from the first line to the last, on every phone number: the second rule sees what the first one left.

## Example

One step, on a library's ISBN column: one rule that deletes every space and hyphen.

```
[ -] ->
```

| Line | Becomes |
| --- | --- |
| `978-0-14-044913-6` | `9780140449136` |
| `978 0 14 044913 6` | `9780140449136` |
| `9780140449136` | `9780140449136` |

## Try it

Lucia Ferraro's customer export has phone numbers typed every way people type them. The new system wants each one as `+61` and nine digits, with nothing else: `(02) 5550 1234` and `0491 570 156` become `+61255501234` and `+61491570156`. Write rules in `rules.txt` that do it, one per line, applied in order.

| Goal | Samples |
| --- | --- |
| spaces, brackets and hyphens removed | `+61 2 5550 1234`, `+61 491 570 156`, `+61-2-5550-4410`, `+612 5550 0189`, `(+61) 491 570 157` |
| a leading 0 becomes +61 | `(02) 5550 1234`, `02-5550-1234`, `0255501234`, `0491 570 156`, `02 5550 9021`, `0491570158`, `(02)5550-3376`, `0491-570-159`, `02 5550 0042` |
| numbers already in +61 form unchanged | `+61491570156`, `+61255501234`, `+61255506010`, `+61491570110` |
| works on a second column | 18 hidden numbers from the export's second phone column, in the same kinds of format |

Stretch goal: a number with only 8 digits has lost its area code, and someone must look it up. Flag each one: `5550 1234` and `5550-8765` become `CHECK: 55501234` and `CHECK: 55508765`. The required goals don't include short numbers, so they pass whatever your rules do with them.

Press **Check** to see which goals you've met. Press **Reset** to go back to the starting file.

## Hint

Clean first, then convert: once only digits (and a `+`) are left, a leading 0 is always the line's first character. Make sure nothing you remove or add touches a number that already starts with `+61`.

## Check

Mode `sub`, one goal per `goal` in `cases.toml`; each number must become what it should after every rule has run. Hidden numbers include two spaces in a row, brackets followed by two spaces and numbers already clean, and two more short numbers for the stretch goal, one with no separator at all (`55501111`). Two rules are enough for the required goals, and a third for the stretch goal, where either `\1` or `\g<name>` passes for the stretch goal's rule. Draws on **Replacing in Python's flavour**, **sed -E: rearranging with groups**, **One idea, several flavours**, **Grouping: ( )**, **Pulling out a field** and **Anchors: ^ and $**.
