+++
key = "sort-the-requests"
work_area = "answer"
project = true
builds_on = ["where-your-words-go", "use-the-approved-tool", "personal-information", "no-secrets", "decisions-about-people", "say-when-ai-helped", "hidden-instructions"]

[check]
type = "answers"

[[check.items]]
label = "Request 1: Mia"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(ok(ay)?(\s+to\s+use(\s+it)?)?|fine)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "Mia is tidying wording for staff, with no customer details and no password. Which guidelines does that touch?"

[[check.items]]
label = "Request 2: Grace"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)(\s+(it|this|that|them|one|these))?(\s+(in|into)(\s+(it|there|the\s+(assistant|tool)))?)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "look at which assistant Grace is using before anything else."

[[check.items]]
label = "Request 3: Daniel"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(remove|redact)(\s+(the\s+|her\s+|his\s+|their\s+|all\s+)?(personal\s+|customer(’s|'s)?\s+)?(details|information|data))?(\s+first)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "the tool is right, but check what the email contains. What does guideline 2 want done to it?"

[[check.items]]
label = "Request 4: Mia"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)(\s+(it|this|that|them|one|these))?(\s+(in|into)(\s+(it|there|the\s+(assistant|tool)))?)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "what is Mia asking the assistant to look at, and what does guideline 3 say about that?"

[[check.items]]
label = "Request 5: Lena"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(ok(ay)?(\s+to\s+use(\s+it)?)?|fine)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "the tool is the approved one and nothing private goes in. Does the result go to a customer or decide something about a person?"

[[check.items]]
label = "Request 6: Lena"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s|this\s+is|this\s+looks\s+like)[\s,]+)*(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)(\s+(it|this|that|them|one|these))?(\s+(in|into)(\s+(it|there|the\s+(assistant|tool)))?)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s+.+|\s*[,(—–]?\s*\(?(guideline|rule)\s*[1-4]\)?((\s*,\s*|\s+)(because|since)\s+.+)?)?'''
hint = "guideline 4 says a person checks and owns what goes to a customer. Does anyone check this one?"

[[check.items]]
label = "Stretch: the number (1 to 4) of the guideline that decides request 6"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((guideline|rule|number|no\.?|#)\s*)?(0?4(\.0+)?|four)\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?)(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
optional = true
hint = "which guideline is about a person checking and owning what goes to a customer?"
+++
# Project: sort the requests

## Concept

This is the chapter's project. There's no new idea in it. You'll sort six requests by Bramble's four AI guidelines, the way Sam Patel would.

The guidelines, for reference:

1. Use only Bramble's approved assistant for work.
2. Never put customers' personal information into it.
3. Never put passwords, keys or access codes into it.
4. A person checks and owns anything that goes to a customer or decides something about a person, and says when AI helped write it.

## Example

A different organisation. A gym has one rule: "Use the gym's approved assistant, never put members' personal details into it, and a person checks anything that goes to members, and says when AI helped." A trainer asks the approved assistant for a four-week beginner running plan to hand to members. She will read it, change it, and add a line saying an assistant helped.

| Box | Answer |
|---|---|
| Trainer's request | ok |

The tool is approved, nothing personal goes in, and a person checks it and says AI helped.

## Try it

For each request, decide: **ok**, **remove details first** or **don't**.

1. **Mia Russo** asks Bramble's approved assistant to tidy the wording of a notice reminding store staff of the stocktake day.
2. **Grace Liu** pastes a supplier contract into a free assistant she found online, because it's quick.
3. **Daniel Okafor** pastes a customer's complaint email, with her name, address and phone number, into the approved assistant to draft a reply that he will read before sending.
4. **Mia Russo** types the live password for the store rostering system into the approved assistant, to ask whether it meets the length rule.
5. **Lena Brandt** asks the approved assistant to suggest a tidier layout for her internal marketing calendar, which only the marketing team sees.
6. **Lena Brandt** asks the approved assistant to draft the sale newsletter, then plans to send it to every customer without reading it first.

A verdict can apply to more than one request. A short reason is welcome after "because" (a dash may come before it), or as a guideline number in brackets, such as "… (guideline 2)".

**Stretch goal:** which guideline number (1 to 4) decides request 6? Type a whole number. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each request, ask three things in turn: is it Bramble's approved assistant, does the text going in hold customers' personal details or a password, and who checks the result before it is used?

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals:

- request 1: ok (also okay, fine, ok to use; a reason may follow, starting with because, since or as, or as a guideline citation);
- request 2: don't (also do not, dont, don’t, no, and any of them followed by a reason);
- request 3: remove details first (also remove first, remove the details, redact first, redact, and any of them followed by a reason);
- request 4: don't;
- request 5: ok;
- request 6: don't;
- stretch: 4 (also guideline 4, number 4, "four" and "I think it's 4"; other numbers fail).

A reason after an answer must start with because, since or as (a comma or dash may come before it), or be a guideline citation such as "(guideline 1)". So a mixed answer such as "ok, remove first" or "ok - remove details first" fails, and so does a dash with no because after it. Lead-ins such as "I think", "I'd say" and "it's" are accepted. It draws on: Where your words go; Use the approved tool; Personal information; No secrets; Decisions about people; Say when AI helped; and Hidden instructions.
