+++
key = "policies-standards-procedures"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "does the text say what Larkspur wants, set a measurable rule, or tell someone what to do step by step?"
+++
# Policies, standards, procedures and guidelines

## Concept

An organisation's own security documents come in four types:

- A **policy** says what the organisation wants and why, in broad terms. Leadership approves it, and it's mandatory.
- A **standard** sets a specific, mandatory requirement that supports a policy, such as a minimum password length.
- A **procedure** gives step-by-step instructions for doing a task.
- A **guideline** is a recommendation. It's helpful advice, and it's optional.

A quick test: broad intent is a policy; a measurable must is a standard; numbered steps are a procedure; a "should consider" is a guideline.

## Example

A school's staff handbook says: "Teachers may find it useful to keep a printed class list in case the network is down."

"May find it useful" is advice nobody has to follow. It's a **guideline**.

## Try it

A page in Larkspur's IT documents reads: "To reset a password: call the user on the number in the HR system, confirm their staff ID, then send a one-time reset link." Which type of document is it?

- **(a)** policy
- **(b)** standard
- **(c)** procedure
- **(d)** guideline

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: it gives steps, not broad intent. b fails: a standard states a requirement, not how to carry out a task. d fails: nothing in it is optional advice.
