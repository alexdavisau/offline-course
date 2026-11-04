+++
key = "repetition"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Using *, + and ?

## Concept

Put `*`, `+` or `?` straight after the item it repeats:

- `[0-9]+` is one or more digits: `7`, `42`, `2048`;
- `[0-9]*` is the same, or nothing at all;
- `-?` is a hyphen or nothing.

Choose by asking: may this part be missing? If not, `+` (or no symbol, for exactly one); if it may, `*` or `?`. `?` allows at most one, `*` any number.

The check still wants the pattern to match the **whole** sample, so every character of a sample must be covered.

## Example

A library's shelf marks are one or more capitals, an optional hyphen, then one digit:

```
[A-Z]+-?[0-9]
```

| Text | Matches? |
| --- | --- |
| `QA7` | yes |
| `QA-7` | yes |
| `Q7` | yes |
| `-7` | no: no capital |
| `QA--7` | no: `?` allows one hyphen at most |

## Try it

Larkspur's order numbers are `ORD`, one or more digits, then optionally one capital letter for a split order.

- Must match: `ORD7`, `ORD2048`, `ORD2048B`
- Must not match: `ORD`, `ORDB`, `ORD12BC`

Start the line with the pattern itself: a line starting with `#` is a note, so `#ORD` would be skipped. Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Ask of each part whether it may be missing: the digits may not, the letter may, and there's never more than one letter.

## Check

Mode `whole`. Matches `ORD7`, `ORD2048`, `ORD2048B` and, hidden, `ORD0`, `ORD95Z`, `ORD31A`; rejects `ORD`, `ORDB`, `ORD12BC` and, hidden, `ORD2048b` (a lower-case letter), `OR7`, `ORD20-48`, `ORD2048-`.
