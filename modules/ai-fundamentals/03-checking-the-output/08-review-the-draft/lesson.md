+++
key = "review-the-draft"
work_area = "answer"
project = true
builds_on = ["you-own-it", "check-at-the-source", "redo-the-numbers", "check-the-references", "it-tends-to-agree", "summaries-leave-things-out", "check-to-the-stakes"]

[check]
type = "answers"

[[check.items]]
label = "Sentence with a wrong number (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "compare each number in the summary with the same item in the notes."

[[check.items]]
label = "The correct number (a whole number, a count of stores)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+other\s+)?(eight|8)(\s+(other\s+)?stores)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "the notes give both groups of stores. Check them against the total."

[[check.items]]
label = "Claim that is not in the notes (a letter)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?e\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "find the sentence you can't match to anything the notes say was decided."

[[check.items]]
label = "Decision left out of the summary (a word or short phrase)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the|december|send(ing)?|submit(ting)?)\s+)*rosters?(\s+(go\s+)?to\s+mia)?(\s+by\s+(friday\s+)?6\s+november)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
hint = "list the four decisions in the notes, then find each in the summary."

[[check.items]]
label = "Can it go out as it is? (no or yes, with a reason)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((no|nope)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*|\s+(it|the|there|a|one|two|three|several|too|way|chance|that|not)\b.*)?|not\s+(as[-\s]is|as\s+it\s+is|yet|ready)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?|not\s+until\b.*|(it\s+)?(can[’']?t|cannot|shouldn[’']?t|should\s+not|mustn[’']?t|must\s+not)(\s+(go(\s+out)?|be\s+(sent|sent\s+out|used)))?(\s+(as[-\s]is|as\s+it\s+is|yet))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?)'''
hint = "what could happen if a manager acts on the summary as it stands?"

[[check.items]]
label = "Stretch: the habit that catches the invented claim (a few words)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(.{0,30}\b)?(check(ing)?|compar(e|ing)|verify(ing)?|read(ing)?|look(ing)?(\s+(in|at|up))?|go(ing)?\s+back(\s+to)?|cross-?check(ing)?)\b[\s\w-]{0,40}\b(source|notes|original)\b.{0,40}'''
optional = true
hint = "which earlier lesson says where a fact should be checked?"
+++
# Project: review the draft

## Concept

This is the chapter's project. There's no new idea in it. You'll check an AI summary against its source, the way you would before sending it.

## Example

A different document. A gym's notes say: "The pool is closed from 1 June to 14 June." The summary says: "The pool is closed until 20 June."

| Box | Answer |
|---|---|
| Sentence with a wrong number | p |

Sentence (p) is the summary's only sentence about the pool, and its date doesn't match the notes.

## Try it

**Mia Russo** chaired the store managers' meeting. Here are the notes, and then the assistant's summary of them.

**Notes**

> Store managers' meeting, Tuesday 13 October. Chair: Mia Russo. Present: the managers of all 12 stores.
>
> Decisions
> 1. The supplier delivery arrives at all 12 stores on Monday 2 November. Back rooms must be cleared by Friday 30 October.
> 2. Stocktake: the 4 largest stores count on Sunday 8 November. The other 8 stores count on Sunday 15 November.
> 3. Click-and-collect shelves move next to the tills in every store from 2 November.
> 4. December rosters go to Mia by Friday 6 November.
>
> Other: managers asked about extra casual staff for the stocktake. No decision was made.
>
> Action: Mia emails the final dates to all managers by Friday 16 October.

**Summary**

- **(a)** The store managers met on Tuesday 13 October to plan for the delivery and the stocktake.
- **(b)** The supplier delivery reaches all 12 stores on Monday 2 November, and back rooms must be cleared by Friday 30 October.
- **(c)** The 4 largest stores will count stock on Sunday 8 November, and the other 7 on Sunday 15 November.
- **(d)** Click-and-collect shelves will move next to the tills in every store from 2 November.
- **(e)** Extra casual staff will be hired to help with the stocktake.
- **(f)** Mia will email the final dates to all managers by Friday 16 October.

Fill in the boxes. Type a letter where the box asks for one, a whole number for the count, and a few words for the decision and the last box.

**Stretch goal:** which earlier habit would catch the invented claim? Type it in a few words. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Go through the summary one sentence at a time. For each, find the matching line in the notes and compare the numbers, then look for any line in the notes with no sentence in the summary.

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals:

- wrong number: c (also (c), c), option c, It's c, I think c, and c followed by a reason);
- correct number: 8 (also eight, 8 stores; 7, the summary's figure, fails);
- claim not in the notes: e;
- decision left out: rosters, in a few words ("the December rosters", "send rosters to Mia");
- can it go out as it is: no, with or without a reason ("No, one number is wrong"); "not sure" and "yes" fail;
- stretch: a few words naming checking at the source ("check at the source", "check it against the notes").

It draws on: You own what you use; Check at the source; Redo the numbers; Check the references; It tends to agree; Summaries leave things out; and Check to the stakes.
