+++
key = "segmentation"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the public must reach it. If it's broken into, what should the attacker still be kept away from?"
+++
# Segmentation: zones in a network

## Concept

A flat network, where every device can reach every other, lets one breach spread everywhere. **Segmentation** splits the network into zones, with firewall rules between them, so a problem in one zone stays there.

- A **DMZ** (also called a **screened subnet**) is a zone for servers the public must reach, such as a website. If one is broken into, the attacker is still outside the internal network.
- **VLANs** (virtual local networks) separate zones on the same physical switches, so zones don't each need their own cabling.
- **Micro-segmentation** goes further: rules around each server or workload, not just each zone.

## Example

A council splits its network into zones: one for staff PCs, one for the rates system, and one for the public library computers.

When a library computer catches a virus, the firewall between zones stops it reaching the rates system. The damage **stays in one zone**.

## Try it

Where should Larkspur's public parcel-tracking website sit?

- **(a)** on the payroll network, where it's best protected
- **(b)** in its own zone for public-facing servers, a DMZ
- **(c)** on Tom's laptop, so he can watch it

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: putting a public server inside the payroll network lets anyone who breaks into it reach payroll. c fails: a laptop isn't a server zone.
