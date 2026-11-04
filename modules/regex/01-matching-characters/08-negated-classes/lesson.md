+++
key = "negated-classes"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Negated classes: [^…]

## Concept

A `^` straight after the opening `[` turns a class around: it then matches any one character that is **not** listed. `[^0-9]` matches any character that isn't a digit: a letter, a space, a full stop, a comma, even letters and marks from other scripts.

It still matches exactly one character, never none.

`^` means "not" only when it comes first inside the brackets. Anywhere else in a class it's plain: `[0-9^]` is a digit or a `^`.

## Example

The pattern `[^aeiou]at`:

| Text | Matches? |
| --- | --- |
| `cat` | yes |
| `3at` | yes: `3` isn't a vowel |
| `oat` | no: `o` is in the list |
| `at` | no: one character short |

## Try it

Ben Tasker logs the depot's cold-room readings by hand: two digits, one separator, one digit. Ben writes the separator as a full stop, a comma or other characters, so the pattern should accept any one character there that isn't a digit.

- Must match: `12.5`, `12,5`
- Must not match: `1225`, `12.55`, `2.5`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Listing the separators you can think of will miss one: describe the separator by what it isn't.

## Check

Mode `whole`. Matches `12.5`, `12,5` and, hidden, `12 5`, `07-3`, `98.6`; rejects `1225`, `12.55`, `2.5` and, hidden, `1.25`, `1295`, `1O.5` (a letter O), `12.x` (so `[0-8]` in any position, or a dot where a digit belongs, fails).
