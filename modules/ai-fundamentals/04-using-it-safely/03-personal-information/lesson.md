+++
key = "personal-information"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(remove\s+)?(\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?e\)?|\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?e\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?e\)?|\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?e\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?|\(?e\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?|\(?e\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?b\)?\s*(,\s*and|,|;|/|&|\+|and)?\s*\(?a\)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "ask of each detail: could someone use it to identify or contact one particular person?"
+++
# Personal information

## Concept

**Personal information** is anything that identifies a person or lets you reach them: a name together with contact details, a home address, an email address, a phone number, an account number.

Before you put text into an assistant, remove or replace those details. Swap a name for "Customer A", or an address for "[address]".

You usually don't need them. The assistant can write a reply, find a pattern or tidy wording without knowing who the person is. If you need the real details later, add them back yourself once you have the result.

## Example

A gym manager wants help answering a member's complaint about a broken locker. The email includes the member's full name, her mobile number and her membership number. She replaces them with "Member A", "[phone]" and "[number]" before pasting it in. The locker and the complaint stay.

## Try it

**Daniel Okafor**, Bramble's customer service lead, wants help drafting a reply to this complaint:

> **(a)** Priya Nair
> **(b)** 14 Wattle Street, Newtown
> **(c)** The casserole dish arrived with a cracked lid
> **(d)** She wants a replacement sent
> **(e)** 0491 572 549

Which details must Daniel take out first? Type the letters, in any order, such as "a, c".

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer is a, b and e, in any order, separated by commas, spaces or "and" (so "a, b, e", "e and a and b" and "b a e" all pass). Adding a letter or leaving one out fails. c and d are what the complaint is about, not who made it, so they stay in.
