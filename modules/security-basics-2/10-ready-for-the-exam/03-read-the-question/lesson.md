+++
key = "read-the-question"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "FIRST: what stops the exposure right now, at your own level?"
+++
# Read the question

## Concept

Exam items are written so that more than one answer looks true. Your job is to pick the **best** one.

- **Watch the key words**: FIRST, MOST, BEST, NOT. "What should you do FIRST?" means several answers are good, in some order.
- **People's safety comes first**, always. Then follow policy and process; a practitioner doesn't improvise around them.
- **Act at your own level**: a staff member reports and contains what's in front of them; they don't run the investigation or decide the punishment.
- **Use only the facts given.** Don't add "but what if…".
- **Eliminate**: strike out the answers that are wrong, then compare the ones left.

## Example

A practitioner smells smoke in the server room while a backup is running. Several things are true: the backup should be protected, the fire must be reported, the server room has an extinguisher.

People's safety comes first, so the best first move is to **get everyone out and raise the alarm**; the backup can wait.

## Try it

A practitioner walks past a colleague's desk. The colleague is away, and the screen is unlocked, showing restricted customer data. What should the practitioner do FIRST?

- **(a)** email the colleague's manager about it later in the week
- **(b)** lock the screen, then tell the colleague
- **(c)** photograph the screen as evidence
- **(d)** nothing: it isn't their desk

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: it leaves the data exposed meanwhile. c fails: a photo makes a second copy of restricted data. d fails: protecting data is everyone's job.
