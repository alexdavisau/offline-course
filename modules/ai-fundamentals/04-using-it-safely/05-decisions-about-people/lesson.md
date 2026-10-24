+++
key = "decisions-about-people"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which option leaves the choice about the applicants with a person?"
+++
# Decisions about people

## Concept

An assistant learns from huge amounts of text written by people, and that text contains unfair patterns. An assistant can repeat them, for example by favouring certain names or backgrounds, without anyone noticing.

So don't let an assistant rank, hire, discipline or judge people. Those decisions affect someone's life, and an assistant can't answer for its choice, and any reason it gives may not be the real one.

It can help around the edges, such as drafting interview questions. A **person** decides, and checks their own decision for bias. Bramble's guideline 4 says the same: a person checks and owns anything that decides something about a person.

## Example

A school principal needs to choose a new teacher. She asks an assistant to suggest interview questions that apply to every candidate, then reads the applications and interviews them herself. She doesn't ask it who is best.

## Try it

**Mia Russo** has 40 applicants for a store assistant job and wants to use the assistant to help.

Which use is fine?

- **(a)** Ask it to rank all 40 applicants, then interview only the top five it picks.
- **(b)** Ask it for interview questions, then read the applications and decide herself.
- **(c)** Ask it to rank them all, because a computer can't be biased the way people can.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason). a fails: ranking lets the assistant decide who is seen. c fails: assistants can repeat unfair patterns from the text they learnt from, so "a computer can't be biased" is wrong.
