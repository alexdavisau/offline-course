+++
key = "passphrases"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask what happens to each habit when one website that used it is breached."
+++
# Strong passwords

## Concept

Passwords are still the most common factor, so how people choose and keep them matters:

- **Length beats complexity.** A long **passphrase** of several unrelated words is far harder to guess than a short jumble like `Tr0ub!e`, and easier to remember.
- **One per account.** Reusing a password means one leaked site unlocks all the others.
- **A password manager** remembers them all, so each can be long and unique.
- **Never share** a password, and never just add a new number when made to change it: attackers try that first.

## Example

A council worker has used `Summer2024` for her work account for years, changing only the year. She also used `Summer2024` on a shopping site. When that site is breached, attackers try `Summer2025` on her work email, and it works.

Reuse let the leak reach her work account, and the predictable change didn't stop it: a **pattern** is no protection.

## Try it

Which of these habits is strongest for Larkspur's staff?

- **(a)** A long, unique passphrase for each account, kept in a password manager.
- **(b)** One complex 10-character password used everywhere.
- **(c)** The same password with a new number on the end each month.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: complexity doesn't help when one leak unlocks every account. c fails: a predictable change is the first thing attackers try.
