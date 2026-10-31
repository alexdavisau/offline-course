+++
key = "alert-triage"
work_area = "answer"
project = true
builds_on = ["read-the-log", "triage", "threat-actors", "asset-lifecycle", "scan-or-pen-test", "red-blue-purple"]

[check]
type = "answers"

[[check.items]]
label = "Handle first (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which alert is still going on, and reaches the most sensitive data?"

[[check.items]]
label = "Failed sign-ins for kmori before the success (a whole number)"
expected = "4"
match = "number"
hint = "only kmori's lines, and stop at the first ok."

[[check.items]]
label = "The routine block that needs no action (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?a\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which one has a control already dealt with?"

[[check.items]]
label = "The end-of-life problem (a letter)"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?e\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which alert is about a maker no longer sending fixes?"

[[check.items]]
label = "(b) was a former contractor using svc-backup's password: the actor type"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((malicious\s+|disgruntled\s+|former\s+)?insider(\s+threat)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "where did the way in come from?"

[[check.items]]
label = "Authorised people try to reach payroll from guest Wi-Fi: vulnerability scan or penetration test?"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((authori[sz]ed\s+)?(penetration|pen)[\s-]?test(ing)?|pentest(ing)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "not a list of possible weaknesses: a real attempt to get through."

[[check.items]]
label = "Stretch: attackers and defenders working side by side"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(purple(\s+team(ing|s)?)?(\s+(exercise|test))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "look back at Red, blue and purple teams."
optional = true
+++
# Project: Monday's alert queue

## Concept

This is the chapter's project. There's no new idea in it. It's Monday morning, Tom is on leave, and you're working through Larkspur's alert queue.

## Example

One alert from a school's queue: "the web filter blocked a student's visit to a gaming site".

| Box | Answer |
|---|---|
| Needs action? | no: a control already stopped it |

Each alert gets the same questions: how much harm, how soon, and has a control already dealt with it?

## Try it

Monday's alerts:

- **(a)** The firewall blocked 300 attempts from an internet scanner on port 23.
- **(b)** `svc-backup`, the backup service account, signed in at 3 am from overseas and began copying the customer database. It normally signs in only from Larkspur's own data centre.
- **(c)** A printer at the north depot is low on toner.
- **(d)** Several failed sign-ins, then a success, for `kmori`, from the office.
- **(e)** The six loading-dock PCs run an operating system whose support ended last month.

The sign-in log:

```
time  account    result where
03:00 svc-backup ok     overseas
07:55 tellery    ok     office
08:10 kmori      fail   office
08:10 kmori      fail   office
08:11 nkovac     ok     office
08:11 kmori      fail   office
08:12 kmori      fail   office
08:12 kmori      ok     office
08:20 lferraro   fail   office
08:21 lferraro   ok     office
```

Fill in the boxes. Type a letter for the first, third and fourth boxes.

**Stretch goal:** what's the name for an exercise where attackers and defenders work side by side? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the first box, ask which alert is still happening and reaches the most sensitive data. For the count, read only `kmori`'s lines and stop at the first `ok`.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- handle first: b (letters accept the usual forms: (b), alert b, It's b);
- kmori's failures before the success: 4 (number match);
- the routine block needing no action: a;
- the end-of-life problem: e;
- the actor behind (b), a former contractor who still knew svc-backup's password: insider (also insider threat, malicious insider);
- the test from guest Wi-Fi to payroll: penetration test (also pen test, pentest, penetration testing, an authorised pen test);
- stretch: purple (also purple team, purple teaming).

It draws on: Read a sign-in log; Triage: what to handle first; Who attacks, and why; Know what you have; Vulnerability scans and penetration tests; and Red, blue and purple teams.
