+++
key = "privileged-and-service-accounts"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "who answers for the bot today, and does it need admin rights to chat with customers?"
+++
# Admin accounts and service accounts

## Concept

Some accounts need extra care.

**Privileged accounts** (admin accounts) can change settings, create users and read almost anything. Keep them few, separate from everyday accounts (an admin uses a normal account for email), protected with MFA, and watched closely.

**Service accounts** are used by programs rather than people: a backup job, an integration, an AI chatbot. They're identities too, and they're easy to forget because no person signs in with them. Each one needs:

- a named **owner** who answers for it;
- only the access its job needs;
- regular review, and removal when it's no longer used.

## Example

A council's nightly backup program runs under a service account. Its owner is the IT manager. It can read the file servers and write to the backup store, nothing else, and it's reviewed with the staff accounts each quarter.

That's a service account treated as an identity: **owned**, limited and reviewed.

## Try it

Larkspur's customer chatbot runs as a service account with admin rights on the booking database. Nobody is listed as its owner. What's the first fix?

- **(a)** Give it an owner and cut it to the access it needs.
- **(b)** Share its password with Tom so he can keep an eye on it.
- **(c)** Leave it: bots aren't people.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: sharing a password adds risk and still leaves it with admin rights and no accountable owner. c fails: a program's account can do as much damage as a person's.
