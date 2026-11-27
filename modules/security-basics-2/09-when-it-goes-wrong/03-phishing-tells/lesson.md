+++
key = "phishing-tells"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?d\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "compare every letter of the sender's address with the real one."
+++
# Spot the phishing email

## Concept

A phishing email usually shows **tells**, clues that it isn't what it claims:

- an **unexpected request**, especially for money, a password or a document;
- **urgency**: act today, or else;
- a **sender address that only looks right**, one letter off the real domain;
- **link text that differs** from where the link really goes;
- a **change of bank details**;
- a **generic greeting** ("Dear customer") from someone who knows you.

One tell can be innocent; a sender's domain that isn't the real one is decisive. A correct domain doesn't prove it's genuine: a real supplier's mailbox can be broken into.

Whatever the tells, never use the contact details in the message to check it. Check through a separate channel you already know, such as a phone number on file.

## Example

A library member gets an email: "Your loans are overdue, pay the fine here". The link text says `library.example.org`, but holding a finger on it shows it really goes to `pay-fines-now.example.net`.

The link text and the real address **differ**: a strong tell.

## Try it

Lucia receives this email. Coastline Packaging, one of Larkspur's suppliers, always emails from `coastline-packaging.example`. Its lines:

- **(a)** Subject: Your March statement
- **(b)** Hi Lucia,
- **(c)** Your March statement is attached. Call us if anything looks wrong.
- **(d)** From: `accounts@coastline-packagng.example`
- **(e)** Coastline Packaging, accounts team

Which line is the strongest tell?

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be d (also accepted: (d), d), line d, option d, D, lead-ins such as It's d, and d followed by a reason). The domain `coastline-packagng.example` is missing an i. a, b, c and e fail: each is what a real statement email would also say.
