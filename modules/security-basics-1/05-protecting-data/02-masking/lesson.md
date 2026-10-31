+++
key = "masking"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "masking hides part of the data and keeps the rest usable. Which option still shows some of it?"
+++
# Masking

## Concept

**Masking** hides part of the data while keeping the rest usable.

Two common uses:

- **On screens and documents**: show only part of a value, such as the last few digits of an account number, so staff can confirm it without seeing all of it.
- **In test data**: replace real names and details with realistic fake ones, so developers can test a system without handling real people's information.

Masking isn't deletion: the data is still there, partly hidden or replaced. And it isn't encryption: there's no key that turns it back. It simply shows people less.

## Example

A vet clinic's developers test a new booking app. Instead of real clients, they use a copy of the database where every owner's name is replaced with a made-up one ("Pat Example") and every phone number with a fake one.

The data still looks and behaves like the real thing. That's **masking** in test data.

## Try it

Which of these is masking?

- **(a)** Larkspur's payment screen shows a card number as `**** **** **** 4821`.
- **(b)** Larkspur deletes the card number.
- **(c)** Larkspur locks the file holding card numbers with a key.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: deleted data isn't hidden, it's gone. c fails: locking with a key is encryption.
