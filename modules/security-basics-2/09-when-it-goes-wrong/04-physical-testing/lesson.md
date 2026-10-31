+++
key = "physical-testing"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "respond as if it's real: what would you do with a real stranger?"
+++
# Physical penetration tests

## Concept

A **physical penetration test** checks people and premises, not just computers. Authorised testers try what a real intruder would: tailgating, impersonating a contractor or courier, phishing staff for door codes, or walking in with a clipboard and a confident manner.

Testers carry a signed **authorisation letter** from the organisation's leadership, saying what they may try. If caught, they show it, and someone checks it with the person who signed it.

Staff should respond **as if it's real**, every time. "It's probably the test" is exactly what a real intruder hopes to hear. The correct response to a test and to a real intruder is the same.

## Example

A man in a high-visibility vest tells a council's front desk he's there to check the server room's air-conditioning. The receptionist checks the bookings, finds nothing, and calls the air-conditioning company on the number in the council's contractor list. They've sent nobody.

She keeps him in reception and calls security. It was a test, and she **passed** it.

## Try it

A "fridge technician" with no booking asks Ben to show him the cold-room controllers. Ben has heard a physical test might be happening this month. What should Ben do?

- **(a)** let him in: it's probably the test
- **(b)** check the bookings, call the company on a known number, and escort him or refuse
- **(c)** let him in, but keep an eye on him

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: a real intruder hopes staff will think exactly that. c fails: watching someone doesn't stop them once they're at the controllers.
