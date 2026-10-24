+++
key = "answers-or-actions"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|answer:?|that[’']?s)\s+)*((option)\s+)?\(?c\)?(\s*[,;:—-]+\s*(i\s.*|\p{L}{2,}.*)|\.(\s+(i\s|\p{L}{2,}).*)?|\s*\(.*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "which task needs something to happen outside the chat, not just words on the screen?"
+++
# Answers or actions

## Concept

Some assistants only write answers. You ask, they reply with text, and nothing else changes.

Others can take actions: send an email, change a file, book a meeting. These are often called **agents**. Whether an assistant can act depends on the tool and on what it has been connected to.

An agent still works by predicting text, so everything you have learned so far still applies. The difference is that its mistakes can now have effects outside the chat. A wrong sentence in a chat sits there until you read it. A wrong email has already gone.

Before using an assistant for a task, ask: does this only need words, or does something need to happen?

## Example

A school office uses an assistant to word a notice about the sports carnival. It writes the text and the secretary copies it into the newsletter herself. That is an assistant that only answers.

Later the school connects a tool that can also send the notice to every family and book the hall. That version is an agent.

## Try it

**Mia Russo** is considering three tasks:

- **(a)** Explaining in plain words what "stock turn" means.
- **(b)** Rewording a paragraph of a store notice so it is shorter.
- **(c)** Emailing a reminder to all 12 store managers and adding the deadline to each manager's calendar.

Which task needs an agent, not just an assistant that writes answers? Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, I think c, C, and c followed by a reason). a fails: an explanation is only words. b fails: rewording gives Mia text she can paste herself; nothing needs to be sent or changed.
