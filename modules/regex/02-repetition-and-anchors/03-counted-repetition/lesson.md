+++
key = "counted-repetition"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Counting: {n} and {n,m}

## Concept

Curly brackets after an item give an exact count, or a range of counts:

| Written | Means |
| --- | --- |
| `{4}` | exactly 4 times |
| `{2,3}` | 2 or 3 times |
| `{2,}` | 2 or more times |

So `[0-9]{4}` is four digits, the same as `[0-9][0-9][0-9][0-9]` but shorter and easier to count.

Write the numbers with a comma and no space. `{2-3}` and `{2, 3}` aren't counts: Python reads them as plain characters, so the pattern quietly matches nothing you meant.

## Example

A bakery's batch codes are two digits, then one or two capitals:

```
[0-9]{2}[A-Z]{1,2}
```

| Text | Matches? |
| --- | --- |
| `12A` | yes |
| `12AB` | yes |
| `1A` | no: one digit |
| `12ABC` | no: three capitals |

## Try it

Larkspur's pallet IDs are 3 or 4 capital letters, a hyphen, then exactly 6 digits.

- Must match: `PAL-204816`, `KMOR-000731`
- Must not match: `PL-204816` (2 capitals), `PALET-204816` (5 capitals), `PAL-20481` (5 digits), `PAL-2048160` (7 digits)

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

The letters have a range of counts and the digits an exact one.

## Check

Mode `whole`. Matches `PAL-204816`, `KMOR-000731` and, hidden, `ZZZZ-999999`, `ABC-000000`; rejects `PL-204816`, `PALET-204816`, `PAL-20481`, `PAL-2048160` and, hidden, `pal-204816`, `PA7-204816`, `PAL 204816`, `PAL204816`, `PAL-20481X`.
