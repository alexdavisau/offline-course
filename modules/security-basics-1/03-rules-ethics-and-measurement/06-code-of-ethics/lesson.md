+++
key = "code-of-ethics"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?d\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the students aren't Tom's clients. Whose future is he helping to build?"
+++
# A code of ethics

## Concept

Many professions publish a code that says how their members should behave. Security professionals often hold powerful access and secrets, so these codes matter.

People who hold an ISC2 certification agree to follow the **ISC2 Code of Ethics**. It has a short preamble, about holding yourself to high ethical standards, and four **canons** (main duties). In our own words:

1. Protect society, the common good and the infrastructure everyone relies on.
2. Act honourably, honestly, justly, responsibly and legally.
3. Serve your **principals** (your employers and clients) diligently and competently.
4. Advance and protect the profession.

Breaking a canon can cost someone their certification. The official text is at https://www.isc2.org/ethics.

## Example

A council IT officer is told to test that every backup can be restored. Short of time, he marks the tests "passed" without running them.

Writing down results he never got is dishonest. That breaks the duty to act **honourably and honestly** (canon 2).

## Try it

Tom holds a security certification. One evening a month he volunteers at a local college, explaining security careers to students and giving feedback on their projects. Which canon does this most directly serve?

- **(a)** Protect society, the common good and the infrastructure.
- **(b)** Act honourably, honestly, justly, responsibly and legally.
- **(c)** Serve principals diligently and competently.
- **(d)** Advance and protect the profession.

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be d (also accepted: (d), d), option d, D, lead-ins such as It's d, and d followed by a reason). a fails: nothing here protects the public or infrastructure directly. b fails: honesty isn't what's at stake. c fails: the students aren't Tom's employer or clients.

Note for reviewers: the plan's Try it asked which canon "comes first" in a conflict. isc2.org (checked 2026-11-01) doesn't state any order of precedence between the canons, so this lesson teaches the four canons only.
