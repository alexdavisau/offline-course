+++
key = "what-is-a-capture"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Python's `re.findall` is given the pattern `id=(\\d+)` and the text `id=7 id=42`. What does it return?"
hint = "The pattern has one capturing group, and it matches twice in the text."

[[check.items.options]]
text = "`['7', '42']`"
correct = true
why = "One capturing group, so findall returns one string per match: the group's text, without `id=`."

[[check.items.options]]
text = "`['id=7', 'id=42']`"
why = "That's what findall returns with no group at all, `id=\\d+`. With a group it returns only the group's text."

[[check.items.options]]
text = "`[('7', '42')]`"
why = "A tuple comes back only when the pattern has several groups, one tuple per match. Here there's one group and two matches."
+++
# Capturing

## Concept

A group does more than hold a pattern together: it also **captures** the text it matched, so a program can take out just that part. Groups are numbered from 1, counting opening brackets from the left.

Python's `re.findall` finds every match in a text and returns a list. What goes in the list depends on the groups:

| Groups in the pattern | Each item in the list |
| --- | --- |
| none | the text of the whole match |
| one | the text that group captured |
| several | a tuple of the groups' texts, in order |

So a group lets you match more than you keep: the text around it must be there for a match, but only the group's part comes back.

## Example

The pattern `qty=([0-9]+)` matches once in the bakery order `rye qty=12`:

| Part | Text |
| --- | --- |
| the whole match | `qty=12` |
| group 1 | `12` |
| `re.findall` returns | `['12']` |

## Try it

Pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

Choice (a): `['7', '42']`. One group, two matches: one string per match, the group's text only. (b) is findall with no group; (c) would need two groups.
