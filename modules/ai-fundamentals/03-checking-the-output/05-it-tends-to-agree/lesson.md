+++
key = "it-tends-to-agree"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?((option)\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "which question leaves the assistant free to say the answer you didn't hope for?"
+++
# It tends to agree

## Concept

Many assistants tend to go along with the way you word a question. Ask "Isn't this plan good?" and you're likely to hear that it is. Ask "Isn't it risky?" about the same plan and you may hear that too.

If you push back on an answer, an assistant may also back down, even when its first answer was right. A reversal after pushing tells you about the pressure, not about the facts.

So ask **neutrally**. Don't signal the answer you want. Ask what the evidence shows, and ask for what might count against your view.

## Example

A vet clinic manager suspects text reminders cut missed appointments. She could ask, "Surely reminders reduce no-shows?" That leans on the answer.

She asks instead: "Here are the no-show counts before and after reminders began. What do they show, and what else could explain the change?"

## Try it

**Grace Liu** believes the new roster has cut overtime at Bramble. She wants an honest read from her assistant.

Which question is neutral?

- **(a)** "The new roster has cut overtime, hasn't it? Please confirm."
- **(b)** "Explain why the new roster cut overtime so much this quarter."
- **(c)** "Here are overtime hours before and after the roster. What do they show?"

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, I think c, C, and c followed by a reason). a fails: a tag question invites a yes. b fails: it assumes the roster cut overtime and asks only for reasons that support that.
