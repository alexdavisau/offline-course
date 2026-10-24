+++
key = "keep-the-conversation-going"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what does the assistant need to know to change a draft, and where does that draft live?"
+++
# Keep the conversation going

## Concept

The first draft is rarely the last. Stay in the same conversation and say **what's wrong and what to change**: "Too formal. Use everyday words and short sentences. Keep the facts."

This works because the draft is already in the context, so the assistant can alter it instead of guessing again. A new chat starts blank and loses it.

"Try again" gives no direction, so you may get something equally off. And don't accept a weak draft because you've already asked once. A follow-up costs one line.

If a chat becomes long or tangled, a fresh one with a short summary can be better.

## Example

A school secretary's draft message to parents is too long. She replies in the same chat: "Too long for a text message. Cut it to two sentences and keep the date and the room."

The assistant shortens that draft, keeping the date and room. She didn't have to retype the request or explain the event again.

## Try it

**Daniel** asked for a reply to a customer. The assistant's draft is correct, but too formal for Bramble's customers.

What is the best follow-up?

- **(a)** Open a new chat and paste the original request again, with "less formal" added.
- **(b)** "That's too formal. Rewrite it in a warm, everyday tone, same facts."
- **(c)** "Try again."

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason). a fails: a new chat loses the draft and everything said so far. c fails: it doesn't say what's wrong, so the next draft may be just as formal.
