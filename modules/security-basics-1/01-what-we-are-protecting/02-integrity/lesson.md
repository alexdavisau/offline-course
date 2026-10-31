+++
key = "integrity"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask in which one the information itself became wrong, whoever caused it."
+++
# Integrity: information stays accurate

## Concept

**Integrity** means information stays accurate and complete, and is changed only by people who are allowed to, in the ways they're allowed to.

Integrity fails when information is changed wrongly: a figure altered, a record deleted, a payment amount edited. It doesn't need an attacker. A typo, a software bug or a bad import breaks integrity just as surely as a criminal does, and accidents are far more common.

Integrity also applies to AI. An AI model learns from its training data, so someone who slips false examples into that data (called **poisoning**) attacks the integrity of everything the model later produces.

## Example

A library updates its loans software. A bug shifts every due date a month later, so borrowers keep books far too long and nobody is told they're overdue.

Nobody stole anything and the system stayed up. The data itself became wrong: that's an **integrity** failure, caused by an accident, not an attacker.

## Try it

Which one is an integrity failure at Larkspur?

- **(a)** A pallet's weight is changed from 480 kg to 840 kg by a typo nobody catches.
- **(b)** The payroll file is seen by a visitor.
- **(c)** The depot Wi-Fi drops out.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: that's confidentiality. c fails: a service dropping out is availability.
