+++
key = "aaa"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Tom isn't deciding anything or checking a password. He's looking back at what happened."
+++
# Who you are and what you did

## Concept

Every time someone uses a system, four separate things happen:

- **Identification**: claiming who you are, such as typing a username.
- **Authentication**: proving that claim, such as entering the password or a code.
- **Authorisation**: deciding what you're allowed to do once you're in.
- **Accounting**: keeping a record of what you actually did, so it can be checked later.

Authentication, authorisation and accounting are often shortened to **AAA**. The exam uses the US spelling, "authorization"; it's the same word.

Keep the four apart. Proving who you are doesn't decide what you may do, and neither one records what you did.

## Example

At a library's self-checkout, a borrower scans her card, then types her PIN. The machine then lets her borrow up to ten books, and the library keeps a list of her loans.

Typing the PIN proves the card is really hers. That step is **authentication**: it proves the claim the card made.

## Try it

**Tom Ellery** is Larkspur's IT and security lead. He opens the record showing which user exported the customer list last Tuesday. Which of the four is he using?

- **(a)** authorisation
- **(b)** accounting
- **(c)** authentication

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: authorisation decided what the user could do, not what they did. c fails: authentication proved who they were at sign-in.
