+++
key = "change-review"
work_area = "answer"
project = true
builds_on = ["control-categories", "control-types", "change-approval", "impact-analysis", "backout-or-fail-forward", "technical-implications", "document-the-change"]

[check]
type = "answers"

[[check.items]]
label = "The missing part of the request"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((tested\s+)?((back[\s-]?out|roll[\s-]?back)(\s+(plan|procedure|steps))?|way\s+back)(\s+(is|was)\s+missing)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which part of a change plan does the request leave out?"

[[check.items]]
label = "Change type"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(normal(\s+change)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "it isn't pre-approved, and nothing is broken."

[[check.items]]
label = "Who approves it"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((hugo(\s+brandt)?[’']?s\s+)?(cab|board|change\s+(advisory|approval|control)\s+board|change\s+board)|hugo(\s+brandt)?\s+and\s+the\s+(cab|board|change\s+advisory\s+board))(\s*,?\s*(chaired|led|run)\s+by\s+hugo(\s+brandt)?|\s+and\s+hugo(\s+brandt)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the person asking for a change doesn't approve it, and nor does one manager alone."

[[check.items]]
label = "Systems affected (a whole number)"
match = "number"
expected = "2"
hint = "count the systems the request names, not the database itself."

[[check.items]]
label = "The reminder sign's control type"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(directive(\s+(control|sign|type))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "compare it with the library sign in **Six types of control**: does this one warn people off, or something else?"

[[check.items]]
label = "The document to update if the database moves server"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((network|architecture|system)\s+)?diagrams?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which document shows where each server is?"

[[check.items]]
label = "Stretch: the restart needed when only the booking app's settings change"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((application|app)(\s+restart)?(\s+only)?|restart(\s+the)?(\s+booking)?\s+(application|app)(\s+only)?)(\s*,?\s*not\s+(a\s+)?service(\s+restart)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "only one program changed, not a background service."
optional = true
+++
# Project: review a change request

## Concept

This is the chapter's project. There's no new idea in it. Sam has sent a change request, and Hugo wants your review before Tuesday's change advisory board.

## Example

One line from a dental practice's change request, and one box of its review:

> "The appointment server crashed at 9 am and patients can't book. Restart it now."

| Box | Answer |
|---|---|
| Change type | emergency |

It's an outage, fixed now and reviewed afterwards. Ask what each line of the request tells you, and what's missing from it.

## Try it

Sam's request:

```
Change:  upgrade the booking database
When:    Saturday, 1 am to 3 am
Tested:  yes, in staging
History: first upgrade at Larkspur
Affects: booking, tracking app
Note:    a sign goes on the booking
         screens reminding staff not
         to start bookings during
         the work
```

Fill in the boxes:

1. the part the request is missing;
2. the type of change;
3. who approves it;
4. how many systems it affects (a whole number);
5. the control type of the reminder sign;
6. the document to update if, later, the database moves to a different server.

**Stretch goal:** if a later change alters only the booking app's own settings, which kind of restart does it need? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the systems affected, count what the "Affects" line names. For the sign, ask whether it stops, warns off or tells people what to do.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- the missing part: backout plan (also a backout plan, a tested backout plan, back-out plan, backout, backout procedure, rollback, rollback plan, rollback steps, a way back, the backout plan is missing; testing and backup fail);
- change type: normal (also a normal change): it's planned for a set time, it has never been done before, so it isn't a routine standard change, and nothing is broken; standard and emergency fail;
- who approves: the change advisory board (also CAB, the CAB, the board, the change board, change approval board, change control board, Hugo's board or CAB, Hugo Brandt's board, Hugo and the CAB, CAB, chaired by Hugo; Hugo or Hugo Brandt alone fails, as in **Who approves a change**: one manager doesn't approve a normal change on his own; Sam, Tom, Hugo and Sam, and the board of directors fail);
- systems affected: 2 (number match: 2, two, 2 systems; 1 and 3 fail);
- the sign: directive (also a directive control, a directive sign, directive type; deterrent and preventive fail);
- the document: network diagram (also diagram, diagrams, the network diagram, architecture diagram, system diagram; policy fails);
- stretch: application restart (also application, app restart, restart the application, restart the booking app, application restart only, application restart, not a service restart; service restart and reboot fail).

It draws on: Four categories of control; Six types of control; Who approves a change; Impact analysis; Back out or fail forward; Technical implications of a change; and Document the change.
