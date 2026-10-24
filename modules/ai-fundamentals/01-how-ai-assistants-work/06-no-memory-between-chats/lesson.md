+++
key = "no-memory-between-chats"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|my\s+answer\s+is|answer:?|i\s+think(\s+it[’']?s)?|i[’']?d\s+say(\s+it[’']?s)?)\s+)?(option\s+)?\(?a\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "yesterday's conversation happened in a different chat. What does a new chat start with?"
+++
# A new chat starts blank

## Concept

A new chat usually starts blank. The assistant doesn't carry anything over from your other chats.

Some assistants have a **memory** or **saved instructions** feature. If you've turned it on, the saved notes are added to what the assistant sees at the start of each chat. You can usually see and edit them.

Don't assume it remembers. If something matters, say it again, or paste it in. Check your tool's settings to see whether it keeps anything, and what.

## Example

A council officer has saved one instruction in her assistant's settings: "Write in plain English, in short sentences."

She can see that note in the settings and edit it. Each new chat starts with it already in place.

Anything she hasn't saved, such as what she asked for last week, is not there.

## Try it

**Lena Brandt**, Bramble's marketing coordinator, starts a new chat and types: "Use the same tone as yesterday's email." No memory or saved instructions are switched on.

What will the assistant do?

- **(a)** It doesn't know which tone she means, so it asks or guesses.
- **(b)** It looks back at yesterday's chat and matches the tone.
- **(c)** It remembers, because assistants keep everything you've ever said.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, It's a, A, and a followed by a reason). b (it can look back at other chats) and c (it remembers everything) fail.
