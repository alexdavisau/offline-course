+++
key = "good-fits"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask what the assistant would need to have in front of it to answer, and whether it has been given that."
+++
# Good fits and poor fits

## Concept

An assistant is a good fit for work where a person reads the result before it is used:

- drafts and rewording;
- summaries;
- ideas and options;
- first passes at analysis.

It is a poor fit for:

- being the **final authority on facts**: it can sound sure and be wrong;
- anything that needs **data it can't see**: it will fill the gap with something plausible;
- **decisions about people**.

Poor fits aren't banned tasks. They are tasks where the assistant can help at most with a first pass, and a person or a source has the last word.

## Example

A vet clinic uses an assistant to reword its newsletter and to brainstorm names for a puppy class. Both are good fits.

It does not treat the assistant as the last word on a medicine dose. The vet checks that against the clinic's own reference.

## Try it

**Mia Russo** has three ideas for the assistant:

- **(a)** Three alternative subject lines for next week's sale newsletter, for Lena to choose from.
- **(b)** How many kettles one store sold last week, from an assistant given no Bramble sales figures.
- **(c)** A first-pass summary of a long supplier email, which Mia then reads against the original text.

Which is the poor fit? Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b or I think b, and b followed by a reason). a fails: ideas for a person to choose from are a good fit. c fails: a summary that the reader checks against the original is a good fit.
