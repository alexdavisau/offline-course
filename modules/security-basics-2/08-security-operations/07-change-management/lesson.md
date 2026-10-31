+++
key = "change-management"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "a good reason for a change doesn't skip the steps."
+++
# Baselines and change management

## Concept

A **secure baseline** is the agreed safe setup for a kind of system: unused services removed, default passwords changed, patches applied. Setting systems up this way is **hardening**.

**Change management** keeps systems on their baseline as they change. A change goes through steps:

1. **request**: what, why and when;
2. **assess**: what could break, and the security impact;
3. **approve**: by someone other than the requester;
4. **test**, then **schedule** it for a sensible time;
5. have a **way back** (a rollback plan) if it goes wrong.

Unplanned changes cause outages. They also hide attacks: if nobody knows what changed, an attacker's change looks like anyone's.

## Example

A library's IT officer wants to update the catalogue server. She files a change request, her manager approves it, she tests it on a spare server, and schedules it for Sunday night with a backup to restore if it fails.

The update fails on Sunday; she restores the backup and the library opens on time. The **way back** saved Monday.

## Try it

Tom wants to switch off an old, insecure protocol on the booking server on the Friday before Christmas, without telling anyone. What does change management need first?

- **(a)** nothing: it's a security fix, so just do it
- **(b)** a change request, assessed and approved, with a test and a way back
- **(c)** wait until something breaks

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: security fixes break things too, and the Friday before Christmas is the booking system's busiest time. c fails: that's no management at all.
