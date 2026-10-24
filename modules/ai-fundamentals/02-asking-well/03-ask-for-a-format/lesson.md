+++
key = "ask-for-a-format"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|answer:?)\s+)?((option)\s+)?\(?a\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "which request leaves the least to the assistant's judgement about length and tone?"
+++
# Ask for a format

## Concept

Ask for "something" and the assistant picks the shape. Its default may be too long, too stiff or laid out the wrong way. Say the shape you want:

- **length**: a number of words, sentences or points;
- **structure**: a heading, bullets, a table, three options;
- **tone**: friendly, formal, plain;
- **reading level**: for a busy customer, for new starters.

Numbers and examples beat adjectives. "Under 30 words" is clearer than "short". You don't need every item every time; name the ones that matter for where the result will be used.

## Example

A vet clinic's receptionist needs a notice for the waiting room. She asks for "a notice about vaccinations". She gets four long paragraphs.

She asks again: "A waiting-room notice about annual vaccinations: a short heading, three bullet points, plain words, calm tone."

The result is the right size and layout for a noticeboard.

## Try it

**Lena Brandt**, Bramble's marketing coordinator, needs three social posts for a new tea towel range. Each must be under 30 words.

Which request is most likely to get that?

- **(a)** "Write three social posts for our new tea towel range. Each under 30 words, friendly tone, no hashtags."
- **(b)** "Write some short social posts for our new tea towel range."
- **(c)** "Write social posts for our new tea towel range. Make them punchy and don't go on."


Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, It's a, A, and a followed by a reason). b fails: "short" and "some" leave length and number to the assistant. c fails: "punchy" and "don't go on" are adjectives, not a number of posts or words.
