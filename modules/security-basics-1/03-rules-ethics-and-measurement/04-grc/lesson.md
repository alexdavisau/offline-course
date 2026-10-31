+++
key = "grc"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the board is asking about meeting rules and proving it. Which part does that?"
+++
# Governance, risk and compliance

## Concept

**GRC** stands for governance, risk and compliance: three activities that keep security tied to the business.

- **Governance**: setting direction and making people accountable. Who decides, who owns what, which policies apply.
- **Risk** management: the cycle from **Risk and controls**, applied across the organisation.
- **Compliance**: meeting the rules that apply (laws, contracts, the organisation's own policies) and being able to **prove** it.

The purpose of GRC is that security serves the business, with no surprises. Its everyday tools are simple: a risk register, a list of controls, and evidence for auditors, such as records of reviews.

## Example

A library's board agrees that the head librarian owns information security, and that she reports to the board on it every three months.

That's deciding who's accountable and how the board stays informed: **governance**.

## Try it

Larkspur's board asks: "Are we meeting the privacy law and our own policies, and can we prove it?" Which part of GRC is the board asking about?

- **(a)** governance
- **(b)** risk
- **(c)** compliance

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c, and c followed by a reason). a fails: the board isn't setting direction or deciding who's accountable. b fails: it isn't asking what could go wrong, but whether rules are met and can be proved.
