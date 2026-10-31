+++
key = "controls-by-purpose"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the stock has already gone. Did the footage stop it, or help someone notice what happened?"
+++
# Preventive, detective and corrective controls

## Concept

The second way to sort controls is by **purpose**, meaning when they act:

- **Preventive**: stops a problem before it happens (a lock, a password, a payment approval step).
- **Detective**: notices a problem while or after it happens (an alarm, a log review, a stocktake).
- **Corrective**: fixes things afterwards (restoring from backup, replacing a broken part).

One control has a kind and a purpose: a camera is physical and detective. Some lists add **deterrent** controls (they discourage, like a warning sign) and **compensating** controls (a substitute when the usual control isn't possible).

## Example

A vet clinic keeps its medicines in a cupboard with a combination lock.

The lock stops anyone without the code from taking medicines in the first place. It's **preventive**.

## Try it

Stock goes missing from Larkspur's loading dock. Ben reviews the camera footage of the dock to find out what happened. Which purpose does the footage serve here?

- **(a)** detective
- **(b)** preventive
- **(c)** corrective

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: the stock was already gone, so the footage didn't stop anything. c fails: watching the footage doesn't return the stock.
