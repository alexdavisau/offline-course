+++
key = "the-context"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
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
- **(c)** It can't see it, so it may ask him to paste it in or make up a summary.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c or I think c, and c followed by a reason). a (it sees his screen) and b (it searches his inbox) fail: both assume content that isn't in the conversation.
