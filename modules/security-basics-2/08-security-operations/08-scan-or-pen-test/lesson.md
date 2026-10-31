+++
key = "scan-or-pen-test"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the question is whether it can really be done, not what might be weak."
+++
# Vulnerability scans and penetration tests

## Concept

Two ways to find weaknesses before attackers do:

- A **vulnerability scan** is automated. A tool checks many systems against a list of known weaknesses (missing patches, weak settings) and reports what it finds. It's broad and quick, and it's run regularly.
- A **penetration test** (pen test) is done by skilled people, authorised to act like attackers. They try to **exploit** weaknesses and chain them together, to show what an attacker could really reach.

A scan says "this door may be unlocked"; a pen test opens it and shows what's behind.

Both need **written permission** and an agreed **scope** (what may be tested, when and how). Without them, testing someone's systems is an attack.

## Example

Each month, a school runs a tool across all its computers to list missing updates and weak settings. This month it lists 14 laptops missing an update.

Broad, automated and regular, checking for known weaknesses: that's a **vulnerability scan**.

## Try it

Larkspur wants to know whether an attacker could really get from the guest Wi-Fi to the payroll system. Which does it need?

- **(a)** a vulnerability scan
- **(b)** a penetration test
- **(c)** a review of the firewall rules

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: a scan lists known weaknesses but doesn't show whether they can be chained to reach payroll. c fails: a rule review reads the rules but doesn't try the path.
