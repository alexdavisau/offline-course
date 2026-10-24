+++
key = "the-context"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|my\s+answer\s+is|answer:?|i\s+think(\s+it[’']?s)?|i[’']?d\s+say(\s+it[’']?s)?)\s+)?(option\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "where would the complaint have to be for the assistant to see it? Think about what is in this conversation."
+++
# The context: what the assistant can see

## Concept

An assistant only sees what's in the conversation. That's its **context**: your messages, any files you attach, and its own earlier replies.

It can't see your screen, your inbox, your folders or your other chats, unless you put the content in. (Some tools can be connected to your files or mail, but then the connection supplies the content. Without one, it's not there.)

So "the email on my screen" means nothing to it. Paste the text in or attach the file, and the assistant can use it.

## Example

A school secretary asks, "Does this policy allow phones in class?"

- With no policy in the chat, the assistant can only answer in general terms.
- She pastes the policy text and asks again. Now the policy is in the context, and the assistant answers from it.

## Try it

**Daniel Okafor**, Bramble's customer service lead, has a customer complaint open in his inbox. In a plain chat, with nothing attached or connected, he types: "Summarise the complaint."

What happens?

- **(a)** The assistant reads his screen and summarises the open complaint.
- **(b)** The assistant searches his inbox for the latest complaint.
- **(c)** It can't see it, so it may ask her to paste it in or make up a summary.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, C, and c followed by a reason). a (it sees his screen) and b (it searches his inbox) fail: both assume content that isn't in the conversation.
