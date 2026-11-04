+++
key = "dot"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# The dot: any one character

## Concept

A `.` (a dot) in a pattern matches **any one character** (except a line break): a letter, a digit, a space or a punctuation mark.

It matches exactly one. Never none, and never two: each dot stands for one position in the text, just as each plain character does.

## Example

A school's form groups are `Y`, a digit, then a letter. The pattern `Y..` takes the two positions after `Y`, whatever they hold:

| Text | Matches? |
| --- | --- |
| `Y7B` | yes |
| `Y10` | yes: a dot matches a digit too |
| `Y7` | no: one character short |
| `Y12B` | no: one character too many |

## Try it

The shelves at Larkspur's depot are labelled `R`, any one character, then `7`.

- Must match: `R17`, `RA7`, `R-7`
- Must not match: `R7`, `R117`, `S17`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

One dot stands for exactly one character, so a label with two characters between `R` and `7` mustn't match.

## Check

Mode `whole`. Matches `R17`, `RA7`, `R-7` and, hidden, `R 7`; rejects `R7`, `R117`, `S17` and, hidden, `r17`.
