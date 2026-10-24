+++
key = "training-cutoff"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "think about when the assistant stopped learning, and whether anything has told it about events since."
+++
# The training cut-off

## Concept

A model learns from text up to a certain date. That date is its **training cut-off**.

After the cut-off it doesn't keep learning as the news happens. It doesn't know about later events, products or changes unless one of two things happens:

- the assistant can search, and does;
- you tell it, in the chat.

Without either, a question about something recent gets one of two results: the assistant says it doesn't know, or it guesses, and a guess is written as fluently as a fact.

## Example

A vet clinic's assistant has a cut-off of June. In October the clinic starts Saturday appointments.

Asked about Saturdays, it's unaware of the change. But the receptionist pastes in the new roster notice first, then asks, and the assistant answers from the notice.

What you put in the chat is something it can use, whatever the date.

## Try it

The assistant's training cut-off is March. Bramble opened a new store in July. **Mia** asks, in a plain chat with no search: "Where is Bramble's newest store?"

What is the likely result?

- **(a)** It can't know about the July store, so it may say so or guess.
- **(b)** It knows, because assistants keep learning from everyone's chats.
- **(c)** It refuses to answer anything about Bramble, as the store is new.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, A, lead-ins such as It's a or I think a, and a followed by a reason). b fails (the "keeps learning" misconception) and c fails (it will answer, just not reliably).
