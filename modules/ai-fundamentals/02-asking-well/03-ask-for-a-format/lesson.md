+++
key = "ask-for-a-format"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|answer:?)\s+)?((it[’']?s|it\s+is)\s+)?((option)\s+)?\(?a\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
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

Numbers beat adjectives. "Under 30 words" is clearer than "short". You don't need every item every time; name the ones that matter for where the result will be used.

## Example

A gym manager asks for "an email about the pool closure". She gets four long paragraphs.

She asks again: "An email to members about the pool closure: one short paragraph, then a bulleted list of the three new class times. Friendly tone, under 80 words."

The result is the right size and layout for a quick read on a phone.

## Try it

**Lena Brandt**, Bramble's marketing coordinator, needs three social posts for a new tea towel range. Each must be under 30 words.

Which request is most likely to get that?

- **(a)** "Write three social posts for our new tea towel range, each under 30 words."
- **(b)** "Write a few short, snappy social posts for our new tea towel range, friendly and fun."
- **(c)** "Write social posts for our new tea towel range. Make them punchy and don't go on."

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, It's a, A, and a followed by a reason). b fails: "a few" and "short" leave length and number to the assistant. c fails: "punchy" and "don't go on" are adjectives, not a number of posts or words.
