+++
key = "check-to-the-stakes"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|(the\s+)?(order|answer)(\s+is)?:?|it[’']?s|it\s+is|that[’']?s|this\s+is)[\s,]+)*\(?b\)?(\s*,\s*(and\s+)?(then\s+)?|\s*;\s*|\s+(and\s+)?then\s+|\s+and\s+|\s*([<>]|/|-+>|=>|→|-+)\s*|\s+)\(?c\)?(\s*,\s*(and\s+)?(then\s+)?|\s*;\s*|\s+(and\s+)?then\s+|\s+and\s+|\s*([<>]|/|-+>|=>|→|-+)\s*|\s+)\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "for each task, ask who is affected if it is wrong, and how hard it would be to undo."
+++
# Check to the stakes

## Concept

You can't check everything to the same depth, and you don't need to. How hard you check depends on **the cost of being wrong**:

- Who sees the mistake or is affected by it?
- How hard is it to undo?
- Does it involve money, people's pay, or a promise to a customer?

Mistakes in an idea list cost almost nothing, so a skim is enough. Mistakes that reach a customer or move money need more: read every line, recompute every figure and check the facts at the source.

Match the effort to the stakes.

## Example

A gym uses an assistant for two jobs. One is a list of ideas for class names, and the manager just skims it. The other is the fee amounts going into the members' direct-debit file, which she recomputes and has a colleague check.

Same assistant, very different checking, because a wrong fee is costly.

## Try it

**Mia Russo** is using the assistant for three jobs:

- **(a)** Working out this week's total of casual staff wages for the payroll run.
- **(b)** Brainstorming ten names for a staff quiz night.
- **(c)** Drafting an email to a customer explaining why their refund was refused.

Put the jobs in order from the one that needs the least checking to the one that needs the most. Type the three letters in order, for example: x, y, z.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b, c, a, in that order. The letters may be separated by commas, spaces, "then", arrows (-> or →) or <, and may be in brackets. Any other order fails: the quiz names cost almost nothing if wrong, the customer email reaches a person outside Bramble, and the payroll total moves money that is hard to put right once paid.
