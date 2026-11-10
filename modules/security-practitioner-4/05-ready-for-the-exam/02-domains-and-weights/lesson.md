+++
key = "domains-and-weights"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "About how many of 90 questions the heaviest domain gives, as a whole number"
match = "number"
expected = "24"
hint = "find the largest weight, take that share of 90, then round to a whole question."

[[check.items]]
label = "The two domains that together make just over half the exam"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((domains?\s+)?(2(\.0)?(\s+threats(,?\s+vulnerabilities,?\s+and\s+attacks)?)?|two|threats(,?\s+vulnerabilities,?\s+and\s+attacks)?)(\s*\(\s*24\s*%\s*\))?(\s*,\s*and\s+|\s*,\s*|\s+and\s+|\s*&\s*|\s*\+\s*|\s+plus\s+)(domain\s+)?(4(\.0)?(\s+(security\s+)?operations)?|four|(security\s+)?operations)(\s*\(\s*27\s*%\s*\))?|(domains?\s+)?(4(\.0)?(\s+(security\s+)?operations)?|four|(security\s+)?operations)(\s*\(\s*27\s*%\s*\))?(\s*,\s*and\s+|\s*,\s*|\s+and\s+|\s*&\s*|\s*\+\s*|\s+plus\s+)(domain\s+)?(2(\.0)?(\s+threats(,?\s+vulnerabilities,?\s+and\s+attacks)?)?|two|threats(,?\s+vulnerabilities,?\s+and\s+attacks)?)(\s*\(\s*24\s*%\s*\))?)(\s*\(\s*51\s*%?\s*\)|\s*\(\s*24\s*%?\s*\+\s*27\s*%?\s*=\s*51\s*%?\s*\)|\s*[,:=—–-]\s*51\s*%?|(\s*,)?\s+(at|making|for|with|is|are|=)\s+51\s*%?|(\s*,)?\s+together((\s+(at|making|for|with|is|are|=))?\s+51\s*%?)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "add the weights two at a time. Only one pair passes 50%."
+++
# Domains and weights

## Concept

SY0-801's objectives fall into five **domains**, each a set share of the questions. As CompTIA publishes them, with the chapters of this course that teach each:

- **1.0 General Security Concepts, 16%**: Controls and change; Hashes, salts and MACs; Keys and certificates.
- **2.0 Threats, Vulnerabilities, and Attacks, 24%**: Threats and where they come from; Weaknesses and attack surfaces; Reading the signs; AI threats.
- **3.0 Security Architecture, 19%**: Architecture choices; Securing the architecture; Protecting data; Resilience and recovery.
- **4.0 Security Operations, 27%**: Hardening and containment; Protecting apps and email; Assets and vulnerabilities; Monitoring; Automation and orchestration; Identity and access; Incidents and investigations.
- **5.0 Security Program Management and Oversight, 14%**: Governance and risk; Third parties and compliance; Audits, testing and awareness.

A weight times 90 gives roughly how many questions a domain brings. Check [comptia.org](https://www.comptia.org) before you book: weights can change.

## Example

How many of 90 questions does 3.0 bring?

```
19% × 90 = 0.19 × 90
         = 17.1
```

About **17** questions. A question is whole, so round at the end.

## Try it

Two boxes, from the weights above:

1. The heaviest domain: about how many of 90 questions does it bring, as a whole number?
2. Which two domains together make just over half the exam? Give their numbers or names.

Type each answer in its box, then press **Check**. Press **Reset** to clear your answers.

## Hint

For box 2, try the pairs with the biggest weights first.

## Check

| Box | Passes |
|---|---|
| Heaviest domain | 24, about 24, 24 questions |
| Two domains | 2 and 4, 2.0 and 4.0, 4 and 2, 2 & 4, 2 + 4, domains 2 and 4, threats and operations, 2.0 Threats, Vulnerabilities, and Attacks and 4.0 Security Operations, 2 and 4 (51%), 2.0 (24%) and 4.0 (27%), 2 and 4 (24% + 27% = 51%), 2 and 4, together 51%, and a reason after because |

Heaviest domain: 4.0 Security Operations, 27%. 27% × 90 = 24.3, so about **24** questions.

- 27 fails: that's the weight, not the questions.
- 24.3 fails: the box asks for a whole number.
- 25 fails: rounded up; 24.3 rounds down.
- 22 and 21.6 fail: 24% × 90, the second-heaviest domain's.
- 0.27 and 243 fail: the share as a decimal, and the product with the point lost.

Two domains: 24% + 27% = **51%**, 2.0 and 4.0. No other pair passes 50%: the next best are 16% + 27% = 43% and 19% + 27% = 46%.

- 1 and 4, 3 and 4, and 2 and 3 fail: 43%, 46% and 43%.
- "2 or 4" fails: the box asks for both together.
- 2.4 fails: it reads as one number.
- 4 alone fails: 27% isn't half. Three domains, such as 2, 3 and 4, fail: that's 70%, not just over half.
