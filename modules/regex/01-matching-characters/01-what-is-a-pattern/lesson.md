+++
key = "what-is-a-pattern"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which text does the pattern `bay` match as a whole?"
hint = "every character must match itself, capitals included, with nothing missing and nothing extra."

[[check.items.options]]
text = "`bay`"
correct = true
why = "Each letter matches itself, in order, with nothing left over."

[[check.items.options]]
text = "`Bay` (capital B)"
why = "Capitals count: `b` doesn't match `B`."

[[check.items.options]]
text = "`bays`"
why = "The `s` is extra, and the pattern must match the whole text."

[[check.items.options]]
text = "`b ay`"
why = "A space is a character too, and the pattern has none."
+++
# What a pattern is

## Concept

A **pattern**, also called a **regular expression** or **regex**, describes a set of texts. A tool reads a text and asks one question: does this text match the pattern?

Most characters in a pattern match themselves: a letter matches that letter, a digit that digit, a space one space. Capitals count, so `A` doesn't match `a`.

In this chapter a pattern must match the **whole** text, from its first character to its last: nothing missing and nothing extra.

If you've taken the Shell course, its file-name patterns (`*.txt`) are a different, smaller language: in a regex, `*` means something else. This course writes patterns in Python's flavour. Its last chapter, **Regex in real tools**, builds on the Shell course's **Pipes and filters** and **Text power tools**; the rest needs no shell.

## Example

The pattern `cold`:

| Text | Matches? |
| --- | --- |
| `cold` | yes |
| `Cold` | no: `C` isn't `c` |
| `cold room` | no: ` room` is extra |
| `col` | no: the `d` is missing |

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (a): `bay`. `Bay` fails on the capital, `bays` has an extra character, `b ay` an extra space.
