+++
key = "what-is-greedy"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "The pattern `<.*>` is searched for in the text `<b>hi</b>`. What is the first match?"
hint = "`.*` is greedy: it takes as much as it can, as long as a `>` still follows."

[[check.items.options]]
text = "`<b>`"
why = "That's what the lazy `<.*?>` would find. `.*` doesn't stop at the first `>` it can."

[[check.items.options]]
text = "`<b>hi</b>`"
correct = true
why = "`.*` runs on to the last `>` in the line, so the match takes in the whole text."
+++
# Greedy and lazy

## Concept

A search finds the first place in the line where a match can start. Where the match **ends** is up to the repeats in the pattern.

`*` and `+` are **greedy**: each takes as much of the line as it can, and gives back characters only when the rest of the pattern needs them.

A `?` straight after them makes them **lazy**: `*?` and `+?` take as little as they can, and take more only when the rest of the pattern needs it.

Either way the match starts in the same place; only its length changes.

## Example

The text `"a" and "b"`, searched with two patterns:

| Pattern | First match |
| --- | --- |
| `".*"` | `"a" and "b"`: `.*` runs to the last `"` |
| `".*?"` | `"a"`: `.*?` stops at the first `"` that lets the match finish |

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (b): `<b>hi</b>`. The greedy `.*` takes everything up to the last `>`; the lazy `<.*?>` would give `<b>`.
