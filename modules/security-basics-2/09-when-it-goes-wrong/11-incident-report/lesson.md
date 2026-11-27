+++
key = "incident-report"
work_area = "answer"
project = true
builds_on = ["social-engineering", "phishing-tells", "ir-lifecycle", "bc-vs-dr", "rto-and-rpo", "the-invoice-that-wasnt"]

[check]
type = "answers"

[[check.items]]
label = "Action 1, disconnecting the laptop: the stage"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(contain(ment|ing)?(\s+(it|the\s+incident|the\s+attack))?(\s*(,|and)?\s*eradication(\s*,?\s*and\s+recovery)?)?(\s+(stage|phase))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "it stops the spread; nothing is removed or restored yet."

[[check.items]]
label = "Action 2, the lessons-learned meeting: the stage"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(post[\s-]?incident(\s+activity)?(\s+(review|stage|phase|meeting))?|lessons[\s-]learned(\s+(meeting|stage|phase|review|session))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "this is the last stage, which feeds back into preparation."

[[check.items]]
label = "Hours of finance data lost (to one decimal place)"
expected = "2.5"
match = "number"
hint = "from the noon copy to the moment of corruption."

[[check.items]]
label = "The RPO is 4 hours. Was it met? (yes or no)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|it[’']?s|it\s+is|that[’']?s|answer:?)[\s,]+)*(yes\b|yep\b|yeah\b|it\s+was\s+met\b|met\b).*'''
match = "regex"
hint = "compare the data lost with the most the RPO allows."

[[check.items]]
label = "Paying from a printed list while the system is down: BC or DR?"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(business\s+continuity(\s+plan(ning)?)?|continuity|bcp?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "is this bringing the IT back, or keeping the work going without it?"

[[check.items]]
label = "The email line that proves it wasn't Coastline (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?c\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which line shows where the email really came from? Compare it letter by letter with Coastline's real domain."

[[check.items]]
label = "Stretch: who else must be told under the Notifiable Data Breaches scheme"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(oaic|(the\s+)?office\s+of\s+the\s+australian\s+information\s+commissioner(\s+\(?oaic\)?)?|(australian\s+)?information\s+commissioner|(privacy\s+)?regulator|(australian\s+)?privacy\s+commissioner)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "look back at Laws and regulations in Security basics, part 1."
optional = true
+++
# Project: the incident report

## Concept

This is the chapter's project. There's no new idea in it. Tom is writing the report on the invoice incident from **The invoice that wasn't**, and on a second problem the same week. You'll fill in the facts.

## Example

One line from a library's incident report:

"Restored the member database from last night's backup onto a rebuilt server."

| Box | Answer |
|---|---|
| The stage | containment, eradication and recovery (the recovery part) |

Match each action to what it does: stop the spread, remove the cause, bring things back, or learn from it.

## Try it

Tom's notes for the report.

**The invoice email.** Coastline's real domain is `coastline-packaging.example`. The original email's lines:

- **(a)** Hi Kenji,
- **(b)** Our bank has changed. Please pay invoice 5120 ($38,400) to the new account below, today.
- **(c)** From: `accounts@coastline-pakaging.example`
- **(d)** Regards, Accounts team, Coastline Packaging
- **(e)** Phone: 02 5550 0147

**What was done.**

1. "Disconnect Kenji's laptop from the network while it's checked, in case the fake page also installed something."
2. "Hold a lessons-learned meeting and update the payment procedure."

**The finance system.** On Wednesday the finance system's data was corrupted at 2.30 pm. It's backed up every 4 hours, starting at midnight; the last good copy was the noon backup. Its RPO is 4 hours. While it was being restored, Kenji paid two urgent suppliers by bank transfer from a printed list, confirming each by phone.

Fill in the boxes: the incident response stage of action 1 and of action 2; the hours of finance data lost; whether the RPO was met; whether Kenji's printed-list payments were BC or DR; and the line of the email that proves it wasn't from Coastline.

**Stretch goal:** if customers' personal information had been exposed and serious harm was likely, Australia's Notifiable Data Breaches scheme requires telling the affected people. Who else must be told? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the hours lost, count from the last good copy to the moment of corruption, not to the next backup. For the email, find the line that shows where it really came from, and compare it letter by letter with Coastline's real domain.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- action 1's stage: containment (also contain, containment, eradication and recovery);
- action 2's stage: post-incident activity (also post-incident, post incident, lessons learned, post-incident review);
- hours lost: 2.5 (number match: 2.5, 2.50, 2.5 hours; 1.5 and 4 fail);
- RPO met: yes (also yep, yeah, it was met, met; with a reason);
- printed-list payments: business continuity (also continuity, BC, BCP);
- the proving line: c (the lookalike domain; b is a warning sign but doesn't prove anything on its own; e differs from the number on file but proves nothing alone either, as suppliers do use more than one number);
- stretch: the regulator (also OAIC, the Office of the Australian Information Commissioner, the Information Commissioner, the privacy regulator, the privacy commissioner).

It draws on: Social engineering; Spot the phishing email; Responding to an incident; Business continuity and disaster recovery; How long down, how much lost; and The invoice that wasn't.
