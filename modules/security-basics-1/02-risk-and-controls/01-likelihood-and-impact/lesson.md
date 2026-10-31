+++
key = "likelihood-and-impact"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "multiply each pair first, then compare the two products."
+++
# How likely, and how bad

## Concept

A **risk** has two parts:

- **Likelihood**: how likely the harm is to happen.
- **Impact**: how bad it would be if it did.

Neither part alone tells you how much a risk matters. A rare disaster can matter less than a frequent nuisance, or more; it depends on both numbers together.

A common way to compare risks is to rate each part on a small scale, say 1 to 5, and multiply the two ratings. For example, 3 × 2 gives 6. The bigger the product, the bigger the risk.

## Example

A bakery rates two risks from 1 (low) to 5 (high).

- An oven fire: likelihood 1, impact 5. 1 × 5 = 5.
- Late flour deliveries: likelihood 4, impact 2. 4 × 2 = 8.

The fire would be worse, but the late flour happens far more often. Multiplied out, **late flour** is the bigger risk: 8 against 5.

## Try it

Two risks at Larkspur, each rated from 1 to 5:

- **(a)** likelihood 4, impact 2
- **(b)** likelihood 2, impact 5

Multiplying likelihood by impact, which risk is bigger? Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). b scores 10 and a scores 8. a fails: it's the more frequent risk, but frequency alone isn't the size of a risk.
