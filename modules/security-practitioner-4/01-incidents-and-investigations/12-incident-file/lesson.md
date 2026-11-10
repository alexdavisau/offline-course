+++
key = "incident-file"
work_area = "answer"
project = true
builds_on = ["ir-phases-in-depth", "negotiation-and-notification", "order-of-volatility", "chain-of-custody", "hash-the-evidence", "investigation-sources", "build-a-timeline", "the-quiet-weekend"]

[check]
type = "answers"

[[check.items]]
label = "Collected first from prn-bne-2"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((its\s+|the\s+|a\s+)?(memory(\s+(dump|image|capture|contents))?|ram(\s+(dump|image|capture|contents))?|volatile\s+memory|(dump|image|capture|copy)\s+of\s+(its\s+|the\s+)?(memory|ram)|contents\s+of\s+(its\s+|the\s+)?(memory|ram)|(memory|ram)\s+first))((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+|its\s+|a\s+)?(disks?(\s+image)?|hard\s+(disk|drive)|drives?|ssd|storage|swap(\s+file)?|/tmp|(label\s+)?spool(\s+folder)?|queue(\s+database)?(\s+file)?|database|switch(\s+port)?([’']s)?(\s+settings)?|(printers?[’']?\s+)?(event\s+)?logs?|(archived\s+)?backups?))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "of everything on Sam's list, which is gone the moment prn-bne-2 stops?"

[[check.items]]
label = "Phase of putting the queue database back and watching"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((the\s+)?eradication\s*(and|&|/|,)\s*)?recover(y|ing)?(\s+(phase|stage))?|eradication\s+(phase\s+)?(and|&)\s+(the\s+)?recovery(\s+(phase|stage))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(eradication|containment|lessons[\s-]learned|post[\s-]incident(\s+activity)?|preparation|identification|detection(\s+and\s+analysis)?|analysis)(\s+(phase|stage))?)(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the rebuild removed the cause. What brings the service back and keeps an eye on it?"

[[check.items]]
label = "Does vpn.log match its hash at collection?"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(no(pe)?|no\s+(it|they)\s+(doesn[’']?t|does\s+not|don[’']?t|do\s+not)(\s+match)?|no\s+(it[’']?s|it\s+is|it\s+has|it|they[’']?re|they\s+are|they\s+have|they)\s+(different|changed)|it\s+(doesn[’']?t|does\s+not)(\s+match)?|they\s+(don[’']?t|do\s+not)(\s+match)?|(doesn[’']?t|does\s+not|don[’']?t|do\s+not)\s+match|(it\s+|they\s+)?(isn[’']?t|is\s+not|aren[’']?t|are\s+not)\s+(a\s+match|the\s+same|matching)|not\s+(a\s+match|the\s+same|matching)|no\s+match|(a\s+)?mismatch|(they\s+)?differ|(they[’']?re\s+|they\s+are\s+|it[’']?s\s+|it\s+is\s+)?(different|changed)|it\s+(has\s+)?changed)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s+)((because|since)\b.*|(the\s+)?(first|second|2nd|third|3rd|fourth|4th|last|one|two)\s+(hash\s+)?(line|group|half|digits?|characters?)s?\b.*|(a|one|two)\s+(hash\s+)?(line|group|digit|character)s?\b.*|(line|group|digits?|characters?)\s+[0-9a-z]+\b.*|[0-9a-f]{8}\b.*|(it|they|(the\s+)?(files?|logs?|hash(es)?))(['’](s|re|ve))?(\s+(is|are|has|have|was|were))?(\s+been)?\s+(changed|different|differs?|altered|tampered(\s+with)?|modified|corrupted)\b.*|(it|they|the\s+hash(es)?)\s+(doesn[’']?t|does\s+not|don[’']?t|do\s+not)(\s+match)?\b.*)|\s*\(\s*((because|since)\b.*|(the\s+)?(first|second|2nd|third|3rd|fourth|4th|last|one|two)\s+(hash\s+)?(line|group|half|digits?|characters?)s?\b.*|(a|one|two)\s+(hash\s+)?(line|group|digit|character)s?\b.*|(line|group|digits?|characters?)\s+[0-9a-z]+\b.*|[0-9a-f]{8}\b.*|(it|they|(the\s+)?(files?|logs?|hash(es)?))(['’](s|re|ve))?(\s+(is|are|has|have|was|were))?(\s+been)?\s+(changed|different|differs?|altered|tampered(\s+with)?|modified|corrupted)\b.*|(it|they|the\s+hash(es)?)\s+(doesn[’']?t|does\s+not|don[’']?t|do\s+not)(\s+match)?\b.*))?'''
hint = "compare every group of eight, not just the ends."

[[check.items]]
label = "Stakeholder for Lena's finding"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?(hr|human\s+resources|people\s+(and|&)\s+culture)(\s+(team|department|manager|officer))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(legal(\s+(counsel|team))?|lawyers?|accounts|finance|it(\s+team)?|police|tom|management|insurer|board|margaret|hugo|oaic|security(\s+team)?))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "a staff member broke a rule about passwords. Which team handles staff conduct?"

[[check.items]]
label = "Time of the first suspicious event on sync-bne"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((the\s+)?(adm-bne\s+)?((sign[\s-]?in|log[\s-]?in|login)\s+)?(at\s+)?)?((sat(urday)?\s*,?\s*)?(17(th)?\s+oct(ober)?\s*,?\s*)?(at\s+)?|2026-10-17[t\s])0?2[:.]16([:.]52)?(\s*(am|a\.m\.))?(\s*\(?\+11(:00)?\)?)?((\s*,\s*|\s+)(the\s+)?(adm-bne(\s+(sign[\s-]?in|log[\s-]?in|login))?|(sign[\s-]?in|log[\s-]?in|login))(\s+ok)?(\s+from\s+10\.20\.40\.1)?)?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(0?1[:.]47([:.]\d\d)?|0?2[:.](05|14|40|52)([:.]\d\d)?|0?1[:.]00([:.]\d\d)?|lena([’']s\s+\S+)?|lmorris|(the\s+)?(scheduled\s+|verify\s+)?job))(\P{L}.*)?|(\s*,\s*|\s*[—–]\s*|\s+-+\s*)(the\s+(adm-bne\s+)?(sign[\s-]?in|log[\s-]?in|login)|(from\s+)?(vpn-bne|10\.20\.40\.1))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "Lena was on shift, and the verify job runs every night. Which line has no innocent explanation?"

[[check.items]]
label = "The report written after the lessons-learned review"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((the\s+)?(pir|post[\s-]?incident\s+(report|review)(\s*\(pir\))?))((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+|an?\s+)?(incident\s+report|lessons[\s-]learned(\s+(report|review|meeting))?|rca|root[\s-]cause\s+analysis|after[\s-]action\s+report|post[\s-]?mortem|report))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "its exam name has three letters."

[[check.items]]
label = "Stretch: the Australian scheme, or its regulator, for the delivery list"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((the\s+)?(ndb(\s+scheme)?|notifiable\s+data\s+breach(es)?(\s+scheme)?(\s*\(ndb\))?)(\s+(and|&)\s+(the\s+)?(oaic|office\s+of\s+the\s+australian\s+information\s+commissioner(\s*\(oaic\))?|(australian\s+)?information\s+commissioner))?|(the\s+)?(oaic|office\s+of\s+the\s+australian\s+information\s+commissioner(\s*\(oaic\))?|(australian\s+)?information\s+commissioner)(\s+(and|&)\s+(the\s+)?(ndb(\s+scheme)?|notifiable\s+data\s+breach(es)?(\s+scheme)?(\s*\(ndb\))?))?)((\s*,\s*|\s+)(under|in)\s+(the\s+)?((ndb(\s+scheme)?|notifiable\s+data\s+breach(es)?(\s+scheme)?(\s*\(ndb\))?)|privacy\s+act(\s+1988)?(\s*\(cth\))?))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(gdpr|privacy\s+act|asd|australian\s+signals\s+directorate|police|acsc|eu))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "names, addresses and phone numbers, and serious harm likely. Which scheme, or which regulator?"
+++
# Project: the incident file

## Concept

This is the chapter's project. There's no new idea in it. The quiet weekend is over, and Tom is closing the incident file. Some evidence turned up after the weekend, and he wants each finding settled before the file goes to the insurer.

## Example

One box from a council's file on a stolen laptop:

```
laptop.img, SHA-256, first
16 hex digits, at collection:
9c41e0b2 77d3a5f1
now:
9c41e0b2 77d3a5f1
```

| Box | Answer |
|---|---|
| Does the image match its hash at collection? | yes |

Every group matches, so the image is unchanged since it was hashed. Compare every group, not just the first and last.

## Try it

**1. The label server.** `prn-bne-2`, Brisbane's label server, was still running when Sam reached it. His collection list for it, in no order:

```
the label spool folder on its disk,
the switch port's settings,
memory, the queue database file,
the printers' own event logs,
its archived backups
```

**2. The queue database.** After `prn-bne-2` was rebuilt from the gold image, Sam put its print-queue database back from the immutable backup and watched its connections for a week.

**3. vpn.log.** Tom hashed `vpn-bne`'s log as he collected it on Saturday. Before sending it to the insurer, he hashes it again:

```
vpn.log, SHA-256 at collection:
3f9a61c0 7be24d18 90a5e3f2 c4d81b77
0e62a9d4 51fb08c3 a7d2e916 4bc05f3e
vpn.log, SHA-256 now:
3f9a61c0 7be24d18 90a5e3f2 c4d81b77
0e62a9d4 51fb80c3 a7d2e916 4bc05f3e
```

**4. A shared password.** Lena finds that a depot clerk gave the shared admin password for the label server to a contractor last month, against Larkspur's password policy.

**5. sync-bne's night.** Lena worked the night shift from her PC, `10.20.40.31`. The backup verify job runs at 02:05 every night. Nobody from IT worked that night.

```
SYNC-BNE, SAT 17 OCT (+11:00)
01:00:12  backup finished
01:47:12  lmorris  sign-in
          FAILED from 10.20.40.31
01:47:20  lmorris  sign-in OK
          from 10.20.40.31
02:05:00  svc-bkp  verify job
          started (scheduled)
02:16:52  adm-bne  sign-in OK
          from 10.20.40.1
02:40:02  new process started
02:52:44  61 MB sent out
```

**6. The report.** After the lessons-learned review, Tom writes the document that records the incident, its root cause and the actions agreed.

Fill in each box: what Sam collects first from `prn-bne-2`; the phase that putting the database back and watching belongs to; whether `vpn.log` still matches (yes or no); the stakeholder Lena's finding goes to; the time of the first suspicious event in `sync-bne`'s night; and the report's name.

**Stretch goal:** the delivery list copied at 02:52 held customers' names, addresses and phone numbers. Name the Australian scheme that requires notice, or the regulator it's reported to. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Work through each artefact on its own: the order of volatility for the list, the phases for the database, every group of the hashes, who handles staff conduct, which sign-in no one can explain, and the report's exam name.

## Check

| Box | Accepted, ignoring capitals |
|---|---|
| Collected first | memory, RAM, a memory dump, volatile memory, the contents of its RAM |
| Phase | recovery, recover, eradication and recovery, the recovery phase |
| `vpn.log` matches? | no, no it doesn't, no it's different, it doesn't match, they differ, a mismatch, changed |
| Stakeholder | HR, human resources, the HR team, people and culture |
| First suspicious event | 02:16:52, 2:16, 02:16 am, 2026-10-17T02:16:52, the adm-bne sign-in at 02:16, the line `02:16:52 adm-bne sign-in OK from 10.20.40.1` |
| The report | post-incident report, post incident report, post-incident review, PIR |
| Stretch | the Notifiable Data Breaches scheme, NDB, the OAIC, the Office of the Australian Information Commissioner, the NDB scheme and the OAIC |

Each box also takes a short lead-in such as "It's" and a reason after it. Every box but the hashes one also takes a contrast naming a wrong option, such as "memory, not the disk".

Box 1: the spool folder, the queue database, the switch port's settings and the printers' logs fail: each outlasts a crash that memory doesn't, and the switch and the printers aren't even on `prn-bne-2`. Box 2: eradication alone fails: the gold-image rebuild removed the cause, and putting the data back and watching is recovery. Box 3: yes fails: the second line's second group reads `51fb08c3` at collection and `51fb80c3` now. A mismatch means the copy can't be relied on as collected: go back to the sealed original, and log the discrepancy in the custody record. Box 4: legal and accounts fail: a staff member breaking a policy is for HR. Box 5: 01:47 fails (Lena mistyping her own password, from her own PC), and so does 02:05 (the scheduled job); 02:40 and 02:52 came after the sign-in from `vpn-bne`'s inside address. Box 6: incident report, lessons learned and root cause analysis fail. Stretch: GDPR, the Australian Signals Directorate and the Privacy Act fail: the Privacy Act is the law the scheme sits in, not the scheme.

It draws on: **Incident response, phase by phase**, **The order of volatility**, **Chain of custody**, **Hash the evidence**, **Investigation sources**, **Build a timeline**, **Negotiation and notification** and **The quiet weekend**.
