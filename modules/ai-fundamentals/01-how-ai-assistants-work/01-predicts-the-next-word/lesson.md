+++
key = "predicts-the-next-word"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "has anyone connected the assistant to Bramble's files or systems? Think about what it has actually been given."
+++
# An assistant predicts the next word

## Concept

A chat assistant runs on a **language model**. It writes by predicting which word is likely to come next, then the next, and so on. It learnt those patterns from a huge amount of text.

That's why its writing sounds natural. It also means the assistant isn't looking an answer up. Unless it has been set up to search or read particular files, it's producing text that *fits* the question.

Fluent writing is what the model is built to produce. Whether it's correct is a separate question.

## Example

A local council's assistant is asked, "What's the fee for registering a dog?"

- It doesn't open the council's fee schedule.
- It writes the kind of sentence that usually follows that question: a fee notice, in a typical council style.

The wording is convincing. Whether the amount is right depends on what it learnt, not on a lookup.

## Try it

**Mia Russo**, Bramble's store operations manager, opens a plain chat with the assistant and types: "What's Bramble's return policy?" Nothing is attached and nothing is connected.

What is the assistant doing?

- **(a)** Reading Bramble's return policy file.
- **(b)** Writing text that sounds like a typical return policy.
- **(c)** Asking Bramble's systems for the current policy.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason such as "b, because it isn't looking anything up"). a and c fail: they assume the assistant can reach Bramble's files or systems, which nothing in the scenario provides.
