+++
key = "decisions-about-people"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*((option)\s+)?\(?b\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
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

The answer must be b (also accepted: (b), b), option b, It's b, I think b, B, and b followed by a reason). a fails: ranking lets the assistant decide who is seen. c fails: assistants can repeat unfair patterns from the text they learned from, so "a computer can't be biased" is wrong.
