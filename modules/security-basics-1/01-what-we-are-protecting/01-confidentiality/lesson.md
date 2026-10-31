+++
key = "confidentiality"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask in which one somebody saw something they weren't meant to see."
+++
# Confidentiality: only the right people see it

## Concept

Security protects three properties of information, often called the **CIA triad**: confidentiality, integrity and availability. This lesson is the first of them.

**Confidentiality** means only the people meant to see information can see it.

It's broken whenever information reaches someone who shouldn't have it, on purpose or by accident:

- a leak, such as a file posted where anyone can find it;
- snooping, over a shoulder or inside a system;
- an email sent to the wrong person;
- papers left somewhere public.

Nothing has to be changed or deleted for confidentiality to fail. The information can be accurate and still there when needed. The harm is that the wrong person now knows it.

## Example

A school prints its students' report cards, and a teacher leaves the bundle on a bus.

Nothing on the cards is wrong, and the school still has its copies. But strangers can now read students' marks and teachers' comments. That's a **confidentiality** failure: the wrong people have seen the information.

## Try it

All through this course you'll work with **Larkspur Freight**, a freight and cold-storage company with three depots and 140 staff.

Three things happen at Larkspur this week. Which one is a confidentiality failure?

- **(a)** A customer's delivery address is changed by a typo.
- **(b)** The public parcel-tracking website is down for an hour.
- **(c)** A temporary driver reads the HR notes about a colleague.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c or I think c, and c followed by a reason). a fails: the address is wrong, not seen by the wrong person (that's integrity, the next lesson). b fails: the site being down is availability.
