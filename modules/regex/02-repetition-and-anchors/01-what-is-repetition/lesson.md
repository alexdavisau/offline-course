+++
key = "what-is-repetition"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Choose 2: which texts does the pattern `go+d` match as a whole?"
hint = "`+` repeats only the `o` before it, one or more times."

[[check.items.options]]
text = "`god`"
correct = true
why = "One `o` is enough for `o+`."

[[check.items.options]]
text = "`good`"
correct = true
why = "`o+` takes both `o`s."

[[check.items.options]]
text = "`gd`"
why = "`+` needs at least one `o`; it's `*` that allows none."

[[check.items.options]]
text = "`goad`"
why = "`o+` repeats `o` only, and `a` isn't `o`."
+++
# Repeating: *, + and ?

## Concept

Three symbols say how many times **the thing before** them may appear:

| Symbol | Means |
| --- | --- |
| `*` | zero or more times |
| `+` | one or more times |
| `?` | zero or one time: it's optional |

"The thing before" is one item: a single character, a dot or a class. So `ab+` repeats only the `b`, and `[0-9]+` is one or more digits, which needn't be the same digit. The **Groups** chapter's **Grouping: ( )** shows how to repeat a group of several characters.

In a regex `*` doesn't mean "anything", as it does in the shell's file-name patterns: on its own it repeats nothing, so `*` first in a pattern is an error.

## Example

The pattern `ab*c`:

| Text | Matches? |
| --- | --- |
| `ac` | yes: zero `b`s |
| `abc` | yes |
| `abbbc` | yes |
| `adc` | no: `d` isn't `b` |

## Try it

Tick two answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choice (a, b): `god` and `good`. `gd` has no `o`, and `+` needs one; `goad` has an `a`, which `o+` can't match.
