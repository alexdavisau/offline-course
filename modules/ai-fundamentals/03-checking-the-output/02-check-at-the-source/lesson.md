+++
key = "check-at-the-source"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if the assistant is wrong the first time, what makes you think it will notice the second time, or give a different answer?"
+++
# Check at the source

## Concept

To check a fact, go to the **source**: the original document, record or page the fact comes from, such as a policy, a contract, a price list or a spreadsheet.

Asking the assistant "are you sure?" is not a check. It answers the same way it answered the first time: by writing what fits. It may repeat the claim with more confidence, or drop it because you sounded doubtful. Neither tells you the fact is right.

Asking again in a new chat isn't a check either. Two answers that agree can both be wrong.

If a fact matters, find where it is written down and read it there.

## Example

A vet clinic's receptionist asks an assistant how often a puppy needs its booster. It gives a number of weeks.

She asks "are you sure?" and it says yes. That settles nothing. She opens the vaccination schedule the clinic's own vet wrote, and reads the interval there.

## Try it

**Daniel Okafor**, Bramble's customer service lead, asked an assistant for the warranty period on a kettle Bramble sells. It said 24 months. A customer is waiting for his reply.

What is the best way for Daniel to check it?

- **(a)** Ask the assistant "Are you sure?" and go ahead if it says yes.
- **(b)** Ask the same question in a new chat and go ahead if the answer matches.
- **(c)** Look it up in the kettle's own warranty terms, or ask the supplier.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c or I think c, and c followed by a reason). a fails: asking "are you sure?" gets more of the same kind of text, not a check. b fails: two matching answers can both come from the same plausible mistake.
