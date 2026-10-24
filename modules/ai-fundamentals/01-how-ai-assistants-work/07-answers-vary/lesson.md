+++
key = "answers-vary"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((it[’']?s|it is|the answer is|my\s+answer\s+is|answer:?|i\s+think(\s+it[’']?s)?|i[’']?d\s+say(\s+it[’']?s)?)\s+)?(option\s+)?\(?c\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "she asked the same thing twice and the results differed. What does that say about relying on either one?"
+++
# The same question can give different answers

## Concept

Ask an assistant the same thing twice and you can get two different answers. There's some chance built into how it picks the next word.

This is a feature when you want ideas: ask again for more names, more angles, another draft.

It also means one answer isn't *the* answer. If a detail matters, such as a number, a date or a fact, a different run might say something else. Don't take the first reply as settled.

## Example

A school librarian asks an assistant for five names for the reading club. She asks again and gets five different ones.

That's useful: she now has ten to choose from.

If she'd asked for the date of the school fair and got two different dates, that would be a warning.

## Try it

**Grace** asks the assistant to total a list of figures. She asks the same question again and gets a different total.

What does that tell her?

- **(a)** The second answer is the corrected one, so it's right.
- **(b)** The assistant is faulty, so she should report it to IT.
- **(c)** Answers vary between runs, so she should check the total.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be c (also accepted: (c), c), option c, It's c, C, and c followed by a reason). a fails (a later answer isn't automatically a correction) and b fails (variation is how assistants normally work).
