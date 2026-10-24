+++
key = "give-the-background"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the assistant sees only what's in the conversation. Which missing fact changes what the reply says?"
+++
# Give the facts it cannot know

## Concept

An assistant can see only what's in the conversation. It doesn't know your customer, your deadline or what you've already tried, and it usually won't ask unless you tell it to.

So give it the facts it can't know:

- **the situation**: what has happened and what you need;
- **the audience**: who will read the result;
- **what you already have**: a draft, figures, a decision already made.

Include what would change the result. A few relevant facts beat paragraphs of history.

## Example

A council officer types, "Write a newsletter item about the new bin collection."

The assistant doesn't know three things:

- the readers are new residents who have never seen the old schedule;
- the new days start on the first of March;
- she already has a table of days by street, and wants the item to point readers to it.

With those facts, it can write something she can use.

## Try it

**Daniel Okafor**, Bramble's customer service lead, types: "Write a reply to a customer who is complaining about a late delivery." The assistant writes a generic apology.

Which missing fact would improve the reply most?

- **(a)** How long Bramble has been trading, how many stores it has, and what it sells.
- **(b)** The customer's first name and how often they shop with Bramble.
- **(c)** What went wrong, how late it is, and what Bramble can offer.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, C, lead-ins such as It's c or I think c, and c followed by a reason). a fails: company history rarely changes what a reply should say. b fails: a name and shopping history help personalise the greeting, but the reply is still generic without the facts of the problem.
