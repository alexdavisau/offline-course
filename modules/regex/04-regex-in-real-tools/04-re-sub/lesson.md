+++
key = "re-sub"
work_area = "editor"
editable = ["rule.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Replacing in Python's flavour

## Concept

Python replaces with `re.sub`, which does what sed's `s///g` does: every match on a line is replaced. In this course a replacement is written as a **rule**, one line:

```
PATTERN -> REPLACEMENT
```

The line is split at the first ` -> ` (with a space each side). The replacement is plain text, except that `\1` puts back what group 1 matched, and `\g<name>` what a named group matched. An empty replacement is allowed: `[.] ->` deletes every dot. The ends of the line are trimmed, so a replacement can't end in a space.

Python writes `\1`, as sed does; `$1`, which some other tools use, is just the characters `$1` here.

## Example

A sports club's member list, written first name first. Either rule does it:

```
(\w+), (\w+) -> \2 \1
(?P<last>\w+), (?P<first>\w+) -> \g<first> \g<last>
```

| Line | Becomes |
| --- | --- |
| `Okafor, Ada` | `Ada Okafor` |
| `Court 3: Lee, Sam` | `Court 3: Sam Lee` |
| `Court 4 booked` | `Court 4 booked` |

## Try it

Larkspur's payments log shows card numbers in full, and Tom wants them masked before the log is shared. In `rule.txt`, write one rule that keeps only the last group of four digits of each card number, `**** **** **** 4821`, and leaves every line without a card number unchanged:

- `card 4532 0151 1283 4821 paid 64.90` becomes `card **** **** **** 4821 paid 64.90`
- `refund 5425 2334 3010 9904 for kmori` becomes `refund **** **** **** 9904 for kmori`
- `order 2041 for tellery, 3 items` stays as it is
- `callback 0491 570 156 after 5pm` stays as it is
- `ref 1234 5678 9012 sent` stays as it is

A card number here is exactly four groups of four digits with one space between them.

Write your rule in `rule.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Match all four groups, but capture only the last, and write the first three back as stars. What stops a run of four digits from being part of a longer number?

## Check

Mode `sub`: the rule is applied to each line, and each line must become what it should. `\1` and `\g<name>` both pass. Hidden lines: a card number filling the whole line, a line with two card numbers, and two lines whose four groups aren't all four digits long (`12345 6789 0123 4567` and `4532 0151 1283 48210`), and 16 digits in other groups (`12 345 678 901 2345`), which must all stay unchanged.
