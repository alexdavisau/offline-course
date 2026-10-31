+++
key = "shared-responsibility"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "some things stay with the customer whatever the model. Who decides who can sign in?"
+++
# Who secures what in the cloud

## Concept

In the cloud, security is split under the **shared responsibility model**:

- The **provider** secures the cloud itself: its buildings, hardware, network and whatever layers it runs for you.
- The **customer** secures what it puts in the cloud and how it uses it.

Where the line falls moves with the service model. With IaaS the customer runs the operating system and everything above it; with SaaS the provider runs almost everything.

But some things are **always** the customer's: its **data**, **who can access it** (accounts and permissions) and its **settings**. Most cloud breaches, by industry estimates, come from customer mistakes, such as a storage area left open to the public, not from the provider being broken into.

## Example

A school uses a SaaS learning platform. A teacher shares a class folder with "anyone with the link", and the link ends up online.

The platform worked exactly as configured. The setting was the school's, so the leak was the **school's** responsibility.

## Try it

Joy tells Tom a staff member has left. In the SaaS payroll app, who removes the leaver's login?

- **(a)** the payroll provider
- **(b)** Larkspur
- **(c)** nobody: it expires on its own

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: in SaaS the provider runs the app, but who may sign in is always the customer's job. c fails: logins don't expire because someone left.
