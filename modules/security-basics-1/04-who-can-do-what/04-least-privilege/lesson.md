+++
key = "least-privilege"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the team looks things up. Does it ever need to change anything?"
+++
# Least privilege

## Concept

**Least privilege** means giving each person only the access their job needs, and only for as long as they need it.

Extra access is risky even when the person is trusted. If their account is taken over, the attacker gets everything the account can do. If they make a mistake, it can reach further. And every unneeded permission is one more thing to review.

So start from nothing and add what the tasks require. "Read" is enough when the job is only looking things up; "edit" or "admin" is for jobs that change things.

## Example

A vet clinic's receptionist books appointments and takes payments. She doesn't treat animals.

So she gets the booking calendar and the till, but not the pets' medical records. That's **least privilege**: access for the job, nothing more.

## Try it

Lucia's team looks up delivery status for customers who phone in. Which access fits their job?

- **(a)** edit access to every customer record
- **(b)** read-only access to delivery tracking
- **(c)** admin access to the booking system

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a and c fail: looking up a status needs no editing and no admin rights.
