+++
key = "lookahead"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Using a lookahead

## Concept

To put several conditions on one line, give each its own lookahead straight after `^`, each starting `.*` so it looks along the whole line, then write the part that takes the characters:

```
^(?=.*x)(?=.*y).{3,}$
```

This reads: somewhere there's an `x`, somewhere there's a `y`, and the line is 3 or more characters of anything. The order of the lookaheads doesn't matter, because each one starts from the same place, the start of the line.

A lookahead without `.*` checks only the characters straight after where it stands: `^(?=x)` means the line *starts* with `x`.

For passwords, length matters most: a long passphrase of ordinary words is stronger than a short string of symbols (Security basics, part 1, explains why in **Strong passwords**). This lesson is about the pattern, not a rule to force symbols in.

## Example

A school's locker codes: at least 6 characters, with a capital letter and a `#` somewhere:

```
^(?=.*[A-Z])(?=.*#).{6,}$
```

| Text | Matches? |
| --- | --- |
| `blue#Locker` | yes |
| `#B4` | no: only 3 characters |
| `blue locker #4` | no: no capital |

## Try it

Larkspur's sign-up form needs a pattern for its password policy: **at least 12 characters, with at least one digit and at least one letter** anywhere. Spaces and symbols are allowed. The check searches each line, so anchor the pattern to the whole line.

Must match:

- `freight depot 2026`
- `9 green kangaroos run`
- `LARKSPUR2026`

Must not match:

- `parcel42`
- `delivery depot van`
- `204816204816`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Two lookaheads, one for a digit and one for a letter, then the length. Where can the digit be in `9 green kangaroos run`, and is `L` a letter?

## Check

Mode `find`. `^(?=.*[0-9])(?=.*[A-Za-z]).{12,}$` passes, and so does a third lookahead for the length, `(?=.{12,}$)`. Hidden lines: ones that must match with symbols and the digit last, with the only letter first, a long passphrase, and accented letters; ones that must not with exactly 11 characters, with only digits and spaces, and with only digits and symbols.
