+++
key = "no-secrets"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*((option)\s+)?\(?a\)?(\s*[,;:.(—-].*|\s+(because|since|as)\b.*)?'''
match = "regex"
hint = "think about what you can still be sure of once a key has been pasted somewhere you don't control."
+++
# No secrets

## Concept

Passwords, keys and access codes never go into an assistant. That holds even for an approved tool, and even when you only want help with something small, such as fixing the format of a file.

A secret that has been pasted somewhere you don't control should be treated as **exposed**. You can't be sure who or what has seen it, or that you can take it back.

If one does get shared, don't just carry on. Remove it from what was shared, then have it changed (rotated) so the old one stops working. Tell the person who looks after security.

## Example

A volunteer at an animal shelter pastes a spreadsheet of settings into an assistant to tidy it. One cell holds the shelter's wifi password. The password is now out of the shelter's hands, so the right fix is to change the wifi password, not to hope nobody noticed.

## Try it

**Sam Patel**, Bramble's IT and security lead, sees that a colleague has pasted a config file into the approved assistant, and it contains a live access key.

What should Sam do first?

- **(a)** Remove the key from what was shared and have it changed.
- **(b)** Ask the assistant to forget the key, then keep using the same key as before.
- **(c)** Leave it for now, because the approved assistant is allowed to see work files and the key isn't going anywhere else.

Type the letter.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be a (also accepted: (a), a), option a, It's a, I think a, A, and a followed by a reason). b fails: asking an assistant to forget isn't a guarantee, and the old key would still be live. c fails: the approved tool is for work text, but guideline 3 still says no keys, and an exposed key can't be taken back.
