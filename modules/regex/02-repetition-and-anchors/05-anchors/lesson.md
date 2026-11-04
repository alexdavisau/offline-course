+++
key = "anchors"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Anchors: ^ and $

## Concept

**From this lesson on, the check searches for your pattern anywhere in the line**, as grep does. `[0-9]{4}` now matches `Sydney 2000`, because `2000` is in it.

**Anchors** pin a pattern to a place. They match a position, not a character:

- `^` at the start of a pattern matches the start of the line;
- `$` at the end matches the end of the line;
- both together make the pattern cover the whole line, as the check made it until now.

A space before the `$` must be in the pattern, or the line doesn't match: `$` means nothing at all comes after.

In Python, `$` also matches just before a line break at the very end of the text. The samples here never end in one.

## Example

Three patterns on a bakery's sign texts:

| Text | `^sale` | `sale$` | `^sale$` |
| --- | --- | --- | --- |
| `sale today` | yes | no | no |
| `big sale` | no | yes | no |
| `sale` | yes | yes | yes |

## Try it

Tom Ellery is checking an import file of Australian postcodes. A line is valid only if it is exactly a 4-digit postcode.

- Must match: `2000`, `0800`
- Must not match: `20001`, `Sydney 2000`, `2000 ` (a space at the end)

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Without anchors, four digits anywhere in the line will do. Pin both ends.

## Check

Mode `find`. Matches `2000`, `0800` and, hidden, `6000`; rejects `20001`, `Sydney 2000`, `2000 ` and, hidden, `200`, `2O00` (a letter O), `postcode 2000 NSW`. `^\d{4}$` passes too.
