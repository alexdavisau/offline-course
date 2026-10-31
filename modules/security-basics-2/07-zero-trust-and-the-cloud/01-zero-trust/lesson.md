+++
key = "zero-trust"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "under zero trust, does being plugged in at the office count for anything?"
+++
# Zero trust

## Concept

The old way to secure a network was **castle and moat**: a strong edge (the firewall), and anything inside it trusted. Once an attacker got inside, by a stolen login or an infected laptop, they could move freely.

**Zero trust** drops the idea of a trusted inside. Being on the office network earns nothing. Instead:

- **check every request**: who is asking, from which device, is that device healthy, and does the request make sense now;
- **least privilege**: allow only what this request needs;
- **assume a breach**: design as if an attacker is already in, so one foothold doesn't open everything.

The checks happen for each request, every time, wherever it comes from.

## Example

A council officer opens the rates system from home. Under zero trust she signs in with multi-factor sign-in, her laptop is checked for current updates, and she's allowed into her own suburb's records only.

From her office desk the next day, she goes through **exactly the same checks**.

## Try it

Under zero trust, a laptop plugged in at Larkspur's office asks for the payroll system. What happens?

- **(a)** It's allowed: it's inside the office network.
- **(b)** It's checked: who is using it, which device it is, and whether payroll is needed, then allowed or refused.
- **(c)** It's always blocked.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: that's castle and moat, the opposite. c fails: zero trust allows a request once the checks pass.
