+++
key = "encryption"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "symmetric means one key does both jobs."
+++
# Encryption with one shared key

## Concept

**Encryption** scrambles readable data (**plaintext**) into unreadable data (**ciphertext**) using a **key**. Only someone with the right key can turn it back (**decrypt** it).

Data is encrypted in two situations:

- **At rest**: stored on a laptop, a server or a backup.
- **In transit**: travelling across a network, such as a website connection.

In **symmetric** encryption, one shared key both encrypts and decrypts. It's fast, so it protects most stored and sent data. Its hard part is **key sharing**: getting the key safely to the other person, without sending it alongside the data.

## Example

A sports club's treasurer emails the auditor a spreadsheet locked with a password (the shared key). The next day, she reads the password out to the auditor over the phone, not in the email.

The key travelled a different way from the data. That's symmetric encryption with sensible **key sharing**.

## Try it

Kenji sends Larkspur's auditor a spreadsheet locked with symmetric encryption. What must the auditor have to open it?

- **(a)** the same key Kenji used
- **(b)** a different key
- **(c)** nothing

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: a pair of different keys belongs to the other kind of encryption, coming next. c fails: without the key the spreadsheet is unreadable.
