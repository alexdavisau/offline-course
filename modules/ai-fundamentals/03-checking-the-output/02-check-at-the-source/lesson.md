+++
key = "check-at-the-source"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?((option)\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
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
- **(c)** Look it up in the kettle's own warranty terms.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, I think c, C, and c followed by a reason). a fails: asking "are you sure?" gets more of the same kind of text, not a check. b fails: two matching answers can both come from the same plausible mistake.
