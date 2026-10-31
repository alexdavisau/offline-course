+++
key = "quantum-resistant"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which data will still be worth reading in ten or twenty years?"
+++
# Preparing for quantum computers

## Concept

A **quantum computer** works in a very different way from today's computers. A large enough one could break the asymmetric encryption in wide use today. None that large exists yet, but the threat is already real:

- **Harvest now, decrypt later**: attackers can copy encrypted data today and keep it until they can break it. Data that must stay secret for many years is most exposed.

The answer is **quantum-resistant** (or **post-quantum**) cryptography: new asymmetric methods designed to withstand quantum attacks. The US standards body NIST published its first post-quantum standards in 2024.

Symmetric encryption and hashing hold up better: they need longer keys and hashes, not replacing.

## Example

A local council holds land title records that must stay accurate and confidential for 50 years, and the weekly bin collection timetable, which is public.

An attacker who harvests both today gains nothing from the timetable. The **land records** are the ones worth decrypting later.

## Try it

Which of Larkspur's data is most at risk from "harvest now, decrypt later"?

- **(a)** the canteen menu
- **(b)** encrypted contracts that must stay secret for 20 years
- **(c)** the public tracking page

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a and c fail: data that's public, or worthless in a few days, isn't worth decrypting years later.
