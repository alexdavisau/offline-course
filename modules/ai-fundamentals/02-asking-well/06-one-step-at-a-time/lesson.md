+++
key = "one-step-at-a-time"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if the first reply is a whole plan and one part of it is wrong, how easy is that to spot and fix?"
+++
# One step at a time

## Concept

A big job in one request gives a big, mixed result. If one part is wrong, it's hard to spot, and fixing it can disturb the parts that were fine.

Split the job into steps and check each before the next. A typical run: decide the parts, draft one part, adjust it, then move on.

Each check is quick because you're reading a small piece. What you've approved stays in the conversation as context for the next step.

Pick steps you can check at a glance. Dozens of tiny ones are as tiring as one huge one.

## Example

A vet clinic wants a welcome newsletter for new clients.

Instead of "write the whole newsletter", the receptionist goes step by step:

1. "Suggest three topics." She picks one.
2. "Draft that topic in 100 words." She trims it.
3. "Now write a two-line sign-off in the same voice."

At each step she can see what's wrong before it spreads.

## Try it

**Mia** has asked the assistant to "write the whole store-opening plan" for a new Bramble store. The reply is long and she can't tell which parts to trust.

She decides to work in steps. Which should her first step be?

- **(a)** Ask for just a list of the main sections, and check it before going further.
- **(b)** Ask for the whole plan again, then fix whatever turns out to be wrong.
- **(c)** Paste in everything she knows about the store and ask for the whole plan at once.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a or I think a, and a followed by a reason). b fails: it repeats the big request. c fails: more information can help, but one big request still gives a big result that is hard to check.
