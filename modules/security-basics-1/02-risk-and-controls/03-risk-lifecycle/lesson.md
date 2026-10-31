+++
key = "risk-lifecycle"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Larkspur did the first steps once. Which step makes it come back round?"
+++
# Risk management goes round

## Concept

**Risk management** is not done once. It's a cycle, often called the **risk management lifecycle**:

1. **Identify**: list what could go wrong.
2. **Assess**: score each risk's likelihood and impact.
3. **Treat**: decide what to do about each one.
4. **Monitor and review**: watch the risks and the controls, and check the scores again.

Then round again. Risks change whenever the business changes: a new system, a new supplier, a new office, a new law. A risk list that's never reviewed slowly becomes a list of last year's risks.

## Example

A sports club assessed its risks when it ran only weekend training. This year it started a weekday junior program, with children's contact details and medical notes.

At the club's yearly review, the committee spotted the new program and added its risks. The **monitor and review** step caught the change, and the cycle started again at identify.

## Try it

Larkspur scored its risks last year and never looked at them again. Since then it has moved its booking system to the cloud. Which step of the cycle was skipped?

- **(a)** identify
- **(b)** treat
- **(c)** monitor and review

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: Larkspur did identify its risks once; what it missed was going back. b fails: treating comes before review, and nothing says it was skipped.
