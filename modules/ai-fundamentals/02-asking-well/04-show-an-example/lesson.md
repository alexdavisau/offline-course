+++
key = "show-an-example"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "can the assistant see Bramble's other descriptions unless they are in the conversation?"
+++
# Show an example

## Concept

Adjectives such as "warm" or "professional" mean different things to different people, and an assistant has to guess which you mean. An **example** shows it.

Paste one piece that's the way you want, and ask for a new one in the same style. A good example does more than a paragraph of description.

Choose one you'd be happy to send. Say what to copy ("the same tone and length"). If the example holds facts, such as dates or prices, say they aren't to be reused.

## Example

A gym manager asks, "Write a class description for stretching." It comes back long and cheerful, nothing like her other pages.

She starts again and pastes one she likes:

> "Spin Express: 30 minutes, no frills, plenty of sweat. Bring a towel."

Then she adds, "Here's one I like. Match its length and voice for stretching."

The new description comes back short and blunt, like the one she pasted.

## Try it

**Lena** wants a product description for Bramble's cedar spice rack that matches the style of Bramble's other descriptions. Which approach works best?

- **(a)** "Write a description for the cedar spice rack in a warm, simple, practical style that suits a homewares shop."
- **(b)** "Here is one of our descriptions: [pasted]. Write one for the cedar spice rack in the same style."
- **(c)** "Write a description for the cedar spice rack in the style of our existing descriptions."

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason). a fails: adjectives leave the assistant to guess what warm and practical mean. c fails: the assistant can't see Bramble's existing descriptions unless they are in the conversation (or the tool has been given them), and nothing here says they are.
