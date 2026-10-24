+++
key = "context-has-a-limit"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the earlier details are still in the chat window for you. Does that mean the assistant is still using them?"
+++
# The context has a limit

## Concept

The context has a size limit, the **context limit**. In a very long chat, or with very long documents, the earliest details can be dropped, or get less attention. How this works depends on the tool.

The result looks odd. The assistant followed an instruction for an hour, then seems to forget it.

Two fixes:

- start a fresh chat and paste a short list of what matters;
- or restate the key point in your next message.

Shorter chats on one job usually work better than one chat that never ends.

## Example

A council officer is planning an event with an assistant. Two hours in, she notices it has stopped keeping to the budget cap she set at the start.

She types one line, "Reminder: the budget cap is $4,000 and no item may go over it", and the drafts follow it again.

She's restated one point, in the same chat.

## Try it

**Mia** has worked with the assistant for three hours in one chat. At the start she gave it the list of Bramble's 12 stores. Now it's producing plans that leave several stores out.

What's the best fix?

- **(a)** Ask it to scroll back and find the list: the chat is all still there.
- **(b)** Start a fresh chat and paste in the store list and key details.
- **(c)** Keep going: the longer the chat, the more it learns about Bramble.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason). a fails (it assumes everything in a long chat is still being used) and c fails (it assumes the assistant learns about Bramble as the chat grows).
