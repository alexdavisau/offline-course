+++
key = "vpn"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which option keeps the finance system closed to outsiders and protects the café connection?"
+++
# VPNs: a tunnel across an untrusted network

## Concept

On a network you don't control, such as public Wi-Fi, someone can watch or tamper with your traffic. An attacker who secretly sits between you and the service, reading or changing what passes, is a **man in the middle**.

A **VPN** (virtual private network) is an **encrypted tunnel** across an untrusted network:

- **remote access**: one person's device to the organisation's network;
- **site to site**: one office network to another.

**TLS**, the S in HTTPS, protects one connection to one website. A VPN carries **everything** between two points, so it also protects services that aren't encrypted themselves.

## Example

A school has two campuses. Instead of each campus reaching the other's servers over the open internet, their routers are joined by a **site-to-site VPN**.

Staff at either campus reach the shared servers as if they were in one building, and everything between the campuses is encrypted.

## Try it

Kenji is at an airport café and needs Larkspur's finance system, which is reachable only from the office network. What's best?

- **(a)** connect through Larkspur's VPN
- **(b)** ask a colleague to email the files to his personal account
- **(c)** have Tom open remote desktop on the finance server to the internet

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a, and a followed by a reason). b fails: it moves finance data to an account Larkspur doesn't control. c fails: it exposes the server to everyone on the internet.
