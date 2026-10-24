+++
key = "show-an-example"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|answer:?)\s+)?((option)\s+)?\(?b\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "can the assistant see Bramble's other descriptions unless they are in the conversation?"
+++
# Show an example

## Concept

Adjectives such as "warm" or "professional" mean different things to different people, and an assistant has to guess which you mean. An **example** shows it.

Paste one piece that's the way you want, and ask for a new one in the same style. A good example does more than a paragraph of description.

Choose one you'd be happy to send. Say what to copy ("the same tone and length"). If the example holds facts, such as dates or prices, say they aren't to be reused.

## Example

A gym wants class descriptions in a consistent voice. The manager pastes one:

> "Spin Express: 30 minutes, no frills, plenty of sweat. Bring a towel."

Then she asks, "Write one for our stretching class in the same style, same length."

The new description comes back short and blunt, like the first, with no need to describe the voice in words.

## Try it

**Lena** wants a product description for Bramble's cedar spice rack that matches the style of Bramble's other descriptions. Which approach works best?

- **(a)** "Write a description for the cedar spice rack in a warm, simple, practical style."
- **(b)** "Here is one of our descriptions: [pasted description]. Write one for the cedar spice rack in the same style and length."
- **(c)** "Write a description for the cedar spice rack in the style of our existing descriptions." 

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, It's b, B, and b followed by a reason). a fails: adjectives leave the assistant to guess what warm and practical mean. c fails: the assistant can't see Bramble's existing descriptions unless they are pasted into the conversation.
