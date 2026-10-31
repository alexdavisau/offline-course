+++
key = "asymmetric"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "who can open it afterwards? Only the holder of the matching private key."
+++
# Encryption with a key pair

## Concept

**Asymmetric** encryption uses a **key pair**: two keys that work together.

- The **public key** can be shared with anyone. It encrypts data for the owner, and it checks the owner's signatures.
- The **private key** stays secret with its owner. It decrypts what was encrypted with the public key, and it creates signatures.

So to send someone a secret, encrypt it with **their** public key: only their private key opens it. No secret key ever has to be shared.

A **digital signature** works the other way round: the owner signs with their private key, and anyone checks it with the public key. It proves the data wasn't changed (integrity) and who signed it (non-repudiation).

## Example

A local council publishes an important notice on its website and signs it with the council's private key. Residents' software checks the signature with the council's public key.

If the check passes, residents know the notice really came from the council and hasn't been altered. That's a **digital signature**.

## Try it

Lucia wants to send a file that only Larkspur's auditor can open. Which key encrypts it?

- **(a)** Lucia's private key
- **(b)** the auditor's public key
- **(c)** the auditor's private key

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: anything her private key protects can be checked by anyone with her public key, so it isn't secret; that's what signatures are for. c fails: only the auditor holds the auditor's private key.
