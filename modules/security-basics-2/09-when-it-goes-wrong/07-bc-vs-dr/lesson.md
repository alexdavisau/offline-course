+++
key = "bc-vs-dr"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(business\s+continuity(\s+plan(ning)?)?|continuity|bcp?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "is this restoring the IT, or keeping the work going while it's down?"
+++
# Business continuity and disaster recovery

## Concept

When a disruption strikes, two plans work side by side:

- **Business continuity** (BC) keeps the critical work of the business going **during** the disruption: manual workarounds, other sites, other people.
- **Disaster recovery** (DR) restores the **IT** systems and data **afterwards**: rebuilding servers, restoring backups, switching back.

Continuity is about the business carrying on; recovery is about the technology coming back.

A **business impact analysis** comes first: it works out which activities are critical and how long each can stop before the harm is serious. Both plans are built on it.

## Example

A council's main data centre floods. Its IT team brings the rates and planning systems back up at a second data centre and restores the last backups there.

Restoring the IT after the disruption: that's **disaster recovery**.

## Try it

Larkspur's booking system is down for a day. The depots keep loading trucks using paper dockets until it's back. Is that business continuity or disaster recovery?

Type which, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be business continuity (also accepted, ignoring capitals: continuity, BC, BCP, business continuity plan, It's business continuity, and a short reason after it). Disaster recovery fails: that's the Example's council restoring IT; here the work goes on while the IT is still down.
