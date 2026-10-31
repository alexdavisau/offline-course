+++
key = "defence-in-depth"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if one thing fails (a lost key, a picked lock), what still stands in each option?"
+++
# Defence in depth

## Concept

Any single control can fail: a lock gets picked, a password gets guessed, a guard looks away. **Defence in depth** means using several independent layers of control, so that one failure isn't enough for harm to happen.

The layers should be different from each other. Two copies of the same control usually fail the same way: if one key opens both locks, the second lock adds little.

Good layers often mix kinds and purposes: a preventive lock, a detective alarm, a technical password, an administrative check.

## Example

A school office keeps the petty cash in a box. The box is locked; the box sits in a locked drawer; and only one staff member has keys to both, which open with the same key.

That's two locks, but one stolen key opens both. It isn't real **defence in depth**: the layers fail together.

## Try it

Which of these is defence in depth for Larkspur's server room?

- **(a)** One very strong lock on the door.
- **(b)** Three identical locks that all open with one key.
- **(c)** A lock, a badge reader that logs every entry, and a camera.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: a single control, however strong, is one layer. b fails: one key defeats all three, so they're not independent.
