+++
key = "fix-the-request"
work_area = "answer"
project = true
builds_on = ["say-the-task", "give-the-background", "ask-for-a-format", "show-an-example", "set-limits", "one-step-at-a-time", "keep-the-conversation-going"]

[check]
type = "answers"

[[check.items]]
label = "Line that states the task (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?d\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "which line says what to produce, and for whom?"

[[check.items]]
label = "Line that gives the background (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?e\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "which line holds facts the assistant could not know?"

[[check.items]]
label = "Line that sets the format (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?f\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "which line is about the shape: length and layout?"

[[check.items]]
label = "Line that shows an example (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "which line pastes in something to copy?"

[[check.items]]
label = "Line that says what to avoid or do when unsure (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "this one isn't about length. Which line says what to avoid, or what to do when a detail is missing?"

[[check.items]]
label = "How many words the new request allows (a whole number)"
match = "number"
expected = "80"
hint = "find the line that sets the length, and read the number of words it allows."

[[check.items]]
label = "Stretch: the line that could be dropped without changing the result (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
optional = true
hint = "which line does no job at all?"
+++
# Project: fix the request

## Concept

This is the chapter's project. There's no new idea in it. A weak request got a weak draft. You'll look at the rewrite and name what each line does.

## Example

A different request, at a gym. One step only:

- **(p)** "Write a short welcome message for new members, no longer than 60 words."
- **(q)** "Classes start on Monday and the pool is closed until June."

| Box | Answer |
|---|---|
| Line that sets the length | p |

Line (p) is about the size of the result. Line (q) is background.

## Try it

**Mia** needs a notice for store staff about this Sunday's stocktake. Her first request:

> Write something about the stocktake for the staff.

The draft it got:

> Dear Colleagues, Please be advised that a stocktake will be conducted in due course. All personnel are expected to cooperate fully and to ensure that all relevant areas are in an appropriate condition. Further information will be communicated at a later date. We thank you in advance for your understanding and your continued commitment to excellence in all our endeavours.

She rewrites the request as six lines:

- **(a)** Here is last month's notice, as a model of what a good one looks like: "Heads up, team: Saturday's delivery arrives at 7 am. Please be at the back door by 6.45 and bring a trolley." Copy its tone and length, not its details.
- **(b)** Thanks so much for your help with this!
- **(c)** Don't promise any overtime pay. If a detail isn't given here, write [to confirm] instead of guessing.
- **(d)** Write a notice for Bramble's store staff.
- **(e)** The stocktake is this Sunday, 8 am to 2 pm. Each team counts one aisle, and anyone who can't come must tell their manager by Friday.
- **(f)** Use a one-line heading and three bullet points, and write no more than 80 words.

Each line does one job, except one. Fill in the boxes. Type the letter of the line, and for the word count, a whole number.

**Stretch goal:** which line could be dropped without changing the result? Type the letter. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Compare the draft with the six lines. Each line fixes something the draft lacked: no clear task, no facts, no shape, no model, no limit.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals:

- task: d (also (d), d), option d, line d, It's d);
- background: e;
- format: f;
- example: a;
- avoid or unsure: c;
- word count: 80 (also 80 words, eighty, 80.0; other numbers in the lines, such as 3 or 8, fail);
- stretch: b.

Every letter answer may be followed by a short reason. It draws on: Start with the task; Give the facts it cannot know; Ask for a format; Show an example; Set limits; One step at a time; and Keep the conversation going.
