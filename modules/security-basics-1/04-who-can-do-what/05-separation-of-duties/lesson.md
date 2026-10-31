+++
key = "separation-of-duties"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "controls don't rely on trust. What could anyone holding both permissions do alone?"
+++
# Separation of duties

## Concept

**Separation of duties** splits a sensitive task into parts that different people must do, so no one person can complete it alone.

The classic case is money. If one person can set up a new supplier and also approve payments to it, they can create a fake supplier and pay themselves, with nobody else involved. Split the two jobs and fraud needs two people working together, which is much rarer and easier to notice.

A related idea is the **two-person rule**: some actions need two people present or approving at once, such as opening a safe.

## Example

A sports club's treasurer pays the bills. The club's rules say any payment over $500 needs a second committee member to approve it in the banking app.

The treasurer can't move a large sum on her own. That's **separation of duties** at work.

## Try it

Kenji can add a new supplier in Larkspur's finance system **and** approve payments to suppliers. What's the problem?

- **(a)** Nothing: Kenji is trusted.
- **(b)** One person can create a fake supplier and pay it, alone.
- **(c)** Kenji has too few permissions.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: controls don't depend on trusting one person. c fails: the problem is too much access in one place, not too little.
