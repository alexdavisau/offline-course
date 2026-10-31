+++
key = "authentication-factors"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if a badge is lost, whoever finds it can use it. What does that tell you about the kind?"
+++
# Three kinds of proof

## Concept

Authentication is proving who you are. The proof you offer is called a **factor**, and every factor is one of three kinds:

- Something you **know**: a password, a PIN, the answer to a security question.
- Something you **have**: a phone that receives a code, a security key, a badge or card.
- Something you **are**: a fingerprint, a face, a voice. These are called **biometrics**.

Each kind fails differently. What you know can be guessed or tricked out of you; what you have can be lost or stolen; what you are can't be changed if it's ever copied.

## Example

A gym lets members in by pressing a finger on a scanner at the door. No card, no code.

A fingerprint is part of the member's body, so the factor is something you **are**.

## Try it

Larkspur's depot doors open when staff tap their door badge on a reader. Which kind of factor is the badge?

- **(a)** something you know
- **(b)** something you have
- **(c)** something you are

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: nobody has to remember anything to use a badge. c fails: a badge isn't part of the person.
