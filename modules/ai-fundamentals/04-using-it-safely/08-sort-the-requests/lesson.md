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
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(ok(ay)?(\s+to\s+use)?|fine)((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "Mia is tidying wording for staff, with no customer details and no password. Which guidelines does that touch?"

[[check.items]]
label = "Request 2: Grace"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)\b[^,;—]*)?((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "look at which assistant Grace is using before anything else."

[[check.items]]
label = "Request 3: Daniel"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(remove|redact)(\s+(the\s+)?details)?(\s+first)?((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "the tool is right, but check what the email contains. What does guideline 2 want done to it?"

[[check.items]]
label = "Request 4: Sam"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)\b[^,;—]*)?((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "what is Sam asking the assistant to look at, and what does guideline 3 say about that?"

[[check.items]]
label = "Request 5: Lena"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(ok(ay)?(\s+to\s+use)?|fine)((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "the tool is the approved one and nothing private goes in. Does the result go to a customer or decide something about a person?"

[[check.items]]
label = "Request 6: Lena"
match = "regex"
expected = '''(?i)((i\s+think|i[’']d\s+say|i\s+would\s+say|my\s+answer\s+is|it[’']?s|it is|the answer is|answer:?|that[’']?s)\s+)?(don[’']?t|do\s+not|no)(\s+(use|put|paste|send|type|do)\b[^,;—]*)?((\s*,\s*|\s+)(because|since|as)\s+.+|\s*[—–-]+\s*.+)?'''
hint = "guideline 4 says a person checks and owns what goes to a customer. Does anyone check this one?"

[[check.items]]
label = "Stretch: the number (1 to 4) of the guideline that decides request 6"
match = "number"
expected = "4"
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

A different organisation. A gym has one rule: "Use the gym's approved assistant, and never put members' personal details into it." A trainer wants the approved assistant to turn a member's email, which includes her name and mobile number, into a polite reply.

| Box | Answer |
|---|---|
| Trainer's request | remove details first |

The tool is the approved one, so that rule is met. The email holds personal details, so they come out first.

## Try it

For each request, decide: **ok**, **remove details first** or **don't**.

1. **Mia Russo** asks Bramble's approved assistant to tidy the wording of a notice to store staff about a new opening-hours roster.
2. **Grace Liu** pastes a supplier contract into a free assistant she found online, because it's quick.
3. **Daniel Okafor** pastes a customer's complaint email, with her name, address and phone number, into the approved assistant to draft a reply that he will read before sending.
4. **Sam Patel** types the live password for Bramble's stock system into the approved assistant, to ask whether it meets the length rule.
5. **Lena Brandt** asks the approved assistant to suggest a tidier layout for her internal marketing calendar, which only the marketing team sees.
6. **Lena Brandt** asks the approved assistant to draft the sale newsletter, then plans to send it to every customer without reading it first.

**Stretch goal:** which guideline number (1 to 4) decides request 6? Type a whole number. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each request, ask three things in turn: is it Bramble's approved assistant, does the text going in hold customers' personal details or a password, and who checks the result before it is used?

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals:

- request 1: ok (also okay, fine, ok to use; a reason may follow after because, since, as or a dash);
- request 2: don't (also do not, dont, don’t, no, and any of them followed by a reason);
- request 3: remove details first (also remove first, remove the details, redact first, redact, and any of them followed by a reason);
- request 4: don't;
- request 5: ok;
- request 6: don't;
- stretch: 4 (a whole number; words such as "four" also pass).

A reason after an answer must start with because, since, as or a dash, so a mixed answer such as "ok, remove first" fails. Lead-ins such as "I think", "I'd say" and "it's" are accepted. It draws on: Where your words go; Use the approved tool; Personal information; No secrets; Decisions about people; Say when AI helped; and Hidden instructions.
