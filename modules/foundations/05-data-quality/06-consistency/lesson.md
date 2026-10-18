+++
key = "consistency"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+|an?\s+|it(['’]?s|\s+is)\s+)?(consistency|inconsistency|inconsistent|not\s+consistent)(\s+(dimension|problem|issue|rule|failure))?'''
match = "regex"
hint = "neither number can be called wrong yet."
+++
# Consistency

## Concept

**Consistency** asks: does the same fact agree everywhere it appears?

The difference from accuracy is what you know. With accuracy you have a source of truth, and one value is wrong. With consistency you have **two values that disagree**, and you don't yet know which is right. That's the next thing to find out.

## Example

A library's loans system shows 1,200 members. Its finance system shows 1,193. Nobody has checked which is right. That's a **consistency** failure.

## Try it

The café's `items` table lists 19 menu items. The till's button layout has 18. Nobody knows which is right.

Which dimension is that: consistency or accuracy? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be consistency (also accepted: inconsistency, inconsistent, the consistency dimension, a consistency problem, it's inconsistent, it is inconsistent). Accuracy fails.
