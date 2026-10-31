+++
key = "multi-factor"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "sort each pair into know, have and are. Which pair uses two different kinds?"
+++
# Multi-factor means different kinds

## Concept

**Multi-factor authentication** (**MFA**) asks for two or more factors of **different** kinds: say, something you know plus something you have.

The kinds must differ. Two passwords are still one kind, so an attacker who tricks someone out of one password can usually trick them out of the second. A password and a security question are both something you know, so that's one kind too.

With truly different kinds, a stolen password alone isn't enough: the attacker also needs the phone, or the finger.

## Example

A sports club's website asks members for a password, then for their "memorable word".

Both are things the member knows. However many questions it asks, it's still one kind of factor, so it's **not** MFA.

## Try it

**Lucia Ferraro**, Larkspur's customer service lead, signs in to the booking system. Which of these sign-ins is MFA?

- **(a)** a password and a security question
- **(b)** a fingerprint and a face scan
- **(c)** a password and a code from an app on her phone

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Go further

Turn on multi-factor sign-in for your own email and bank accounts. Most offer a code from an app on your phone; it's one of the most effective protections you can add yourself.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: both are something you know. b fails: both are something you are; two proofs, one kind.
