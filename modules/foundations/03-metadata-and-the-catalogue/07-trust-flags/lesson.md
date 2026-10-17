+++
key = "trust-flags"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((the|a)\s+)?(deprecated|deprecation|deprecate)(\s+flag)?'''
match = "regex"
hint = "something newer has taken its place."
+++
# Trust flags

## Concept

A **trust flag** is a short signal on a table or column that tells people whether to rely on it.

![Three trust flags: Endorsed (a steward vouches for it), Warning (use with care, read the reason) and Deprecated (replaced, use the new one).](assets/trust-flags.png)

| Flag | Means |
|---|---|
| **Endorsed** | a steward vouches for it: use it |
| **Warning** | use with care: it's still the right source, but something is wrong with it right now, and the flag says what |
| **Deprecated** | replaced and on its way out: the flag points to what to use instead |

(In Alation, these are *trust flags*: *Endorsement*, *Warning* and *Deprecation*.)

## Example

A library's shelves:

- "**Staff picks**": recommended, so endorsed;
- "**Damaged: see the desk**": still the book you want, with a warning;
- "**Withdrawn: see the new edition**": replaced, so deprecated.

## Try it

`items_2024` is last year's copy of the café's menu. One old price report still reads it, so it's still refreshed, but the `items` table has replaced it.

Which flag fits `items_2024`: endorsed, warning or deprecated? Type one word.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be deprecated (also accepted: deprecation, the deprecated flag). Warning and endorsed fail.
