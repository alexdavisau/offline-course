+++
key = "trusted-context"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which source is kept by someone responsible for it, and is up to date for the question?"
+++
# Trusted, current context

## Concept

An assistant answering from its general training may be out of date, and it knows little or nothing about your organisation's own records. Answers get better when you point it at **trusted, current sources** and ask it to work from those.

*Trusted* means someone responsible keeps the source right. *Current* means it covers the period you are asking about. A maintained report, a policy or a data set fits (in Alation, a data product and its trust flags are this kind of trusted context).

This is the context idea from earlier, chosen with care. It also gives you something to check against. You still read the answer, but now you know where to look.

## Example

A school wants to know how many students are enrolled in Year 7. Asked from its general training, the assistant would guess.

Pointed at this term's enrolment register and asked to answer from it, the assistant can give a figure the office can check in that register.

## Try it

**Grace Liu** asks an agent: "How did online shop sales last quarter compare with target?"

Which source should it work from?

- **(a)** The finance team's current sales report for last quarter, which the team keeps up to date.
- **(b)** Last year's quarterly summary that Grace saved to her desktop, since it has the same layout.
- **(c)** Its general training, which has seen sales figures for thousands of retailers.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a or I think a, and a followed by a reason). b fails: it is a trusted layout but the wrong, out-of-date period. c fails: general training is not Bramble's figures.
