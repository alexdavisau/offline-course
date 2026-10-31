+++
key = "name-the-failure"
work_area = "answer"
project = true
builds_on = ["confidentiality", "integrity", "availability", "aaa", "non-repudiation", "privacy", "threats-vulnerabilities-risks"]

[check]
type = "answers"

[[check.items]]
label = "Incident a: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(confidentiality|confidential|loss\s+of\s+confidentiality)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "who now knows the prices who shouldn't?"

[[check.items]]
label = "Incident b: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(availability|available|loss\s+of\s+availability)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask what customers couldn't do, not what an attacker could read."

[[check.items]]
label = "Incident c: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(integrity|loss\s+of\s+integrity)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "were the invoice amounts still right?"

[[check.items]]
label = "Incident d: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(vulnerability|weakness)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "nothing has happened yet. What has the check found?"

[[check.items]]
label = "Incident e: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(privacy|privacy\s+breach|breach\s+of\s+privacy)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the data wasn't stolen. What were customers told it would be used for?"

[[check.items]]
label = "Incident f: the term"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(non[\s-]?repudiation|repudiation)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what can't anyone show about the email?"

[[check.items]]
label = "Stretch: the incident where no security control failed (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?e\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "privacy is not the same as security."
optional = true
+++
# Project: name the failure

## Concept

This is the chapter's project. There's no new idea in it. Six things go wrong, or nearly wrong, at Larkspur. For each one, you'll name what it shows, using the ideas from this chapter.

## Example

One incident at a vet clinic:

The clinic's online booking page shows a wrong price for every vaccination for a week, because a staff member typed the new prices into the wrong column.

Nobody saw anything secret and the page stayed up. The information was wrong, so it shows a failure of **integrity**.

| Box | Answer |
|---|---|
| Incident p | integrity |

Ask what went wrong with the information: who saw it, whether it was right, and whether people could use it.

## Try it

The terms to choose from:

- **confidentiality**: information reached someone who shouldn't see it;
- **integrity**: information became wrong or incomplete;
- **availability**: people couldn't use a system or information when they needed it;
- **privacy**: personal information was used or shared in a way people weren't told about;
- **non-repudiation**: nobody can show who did something;
- **vulnerability**: a weakness was found, but no harm has happened yet.

Six incidents at Larkspur. For each one, type the one term that fits it best. Each term fits exactly one incident.

- **(a)** Larkspur's draft prices for next year's tender are left on a café table.
- **(b)** Ransomware scrambles the booking system's files for a day. Nothing was copied out.
- **(c)** A script error doubles every invoice amount overnight.
- **(d)** A check finds the cold-room temperature controllers still use the maker's default password. Nothing has happened yet.
- **(e)** Customer email addresses collected for delivery updates are sold to a company that sells mailing lists.
- **(f)** An email ordering a stock write-off came from the shared depot inbox, and nobody can show who sent it.

Fill in the boxes. Type the term.

**Stretch goal:** which incident is a problem even though no security control failed? Type the letter. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each incident ask three questions in turn: did someone see what they shouldn't, did the information become wrong, and could people still use it? If none fits, look at the people involved: was it personal information, or a missing record of who acted?

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- a: confidentiality (also confidential, loss of confidentiality);
- b: availability (also available, loss of availability); confidentiality fails, since nothing was copied out;
- c: integrity (also loss of integrity);
- d: vulnerability (also a vulnerability, weakness);
- e: privacy (also privacy breach, breach of privacy);
- f: non-repudiation (also nonrepudiation, non repudiation, repudiation);
- stretch: the letter e (also (e), e), incident e, It's e). Nothing leaked, broke or went down: Larkspur chose to sell the addresses, which is a privacy failure, not a security one.

It draws on: Confidentiality: only the right people see it; Integrity: information stays accurate; Availability: there when it's needed; Who you are and what you did; Non-repudiation: no credible denial; Privacy is not the same as security; and Assets, threats, vulnerabilities and risks.
