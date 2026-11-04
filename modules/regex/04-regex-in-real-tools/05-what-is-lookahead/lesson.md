+++
key = "what-is-lookahead"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Choose 2: which texts does `^(?=.*[0-9])[a-z0-9]{8,}$` match?"
hint = "Check the two conditions one at a time: is there a digit somewhere, and is the whole text 8 or more lower-case letters and digits?"

[[check.items.options]]
text = "`depot2026`"
correct = true
why = "It has a digit, and its 9 characters are all lower-case letters or digits."

[[check.items.options]]
text = "`larkspur9`"
correct = true
why = "One digit is enough, wherever it is, and it has 9 characters from the class."

[[check.items.options]]
text = "`larkspur`"
why = "8 characters from the class, but no digit, so the lookahead fails."

[[check.items.options]]
text = "`dep0t`"
why = "It has a digit, but only 5 characters: the class needs 8 or more."
+++
# Looking ahead without taking

## Concept

A **lookahead** checks what comes next without taking it:

- `(?=…)` must follow here;
- `(?!…)` must not follow here.

It matches no characters, so the rest of the pattern starts from the same place. That is what makes it useful at the start of a line: `^(?=.*x)` means "somewhere on this line there's an `x`", and then the pattern goes on from the start as if nothing had been checked. Several lookaheads in a row put several conditions on one line.

Python and PCRE have lookaheads. `grep -E`, `sed -E` and Rust's regex don't: there, check each condition with its own `grep` in a pipe.

## Example

`^(?!.*[A-Z])[a-z ]+$`, a club's team names with no capital letter anywhere:

| Text | Matches? |
| --- | --- |
| `red kites` | yes |
| `Red kites` | no: the lookahead finds `R` |
| `red kites 2` | no: `2` isn't in the class |

## Try it

Pick two answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choice (a) and (b): `depot2026` and `larkspur9`. `larkspur` has no digit for the lookahead, and `dep0t` is too short for `{8,}`.
