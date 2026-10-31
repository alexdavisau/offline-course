+++
key = "rule-reader"
work_area = "answer"
project = true
builds_on = ["ports-and-protocols", "firewalls", "read-a-rule-list", "segmentation"]

[check]
type = "answers"

[[check.items]]
label = "1. Internet to web server, 443"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(allow(ed|s)?|permit(ted|s)?|accept(ed|s)?)(\s+(it|the\s+connection|the\s+traffic))?|let\s+through|gets\s+through)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(1|one)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the web server sits in the DMZ so the public can reach it. Which rule fits?"

[[check.items]]
label = "2. Internet to dispatch server, 443"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(den(y|ied|ies)|block(ed|s)?|drop(ped|s)?|reject(ed|s)?|refuse(d|s)?)(\s+(it|the\s+connection|the\s+traffic))?|not\s+allowed|it\s+(denies|blocks|drops)\s+it)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(8|eight)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "rule 3 allows 443 to the dispatch server, but from where?"

[[check.items]]
label = "3. IT admin laptop to dispatch server, 3389"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(den(y|ied|ies)|block(ed|s)?|drop(ped|s)?|reject(ed|s)?|refuse(d|s)?)(\s+(it|the\s+connection|the\s+traffic))?|not\s+allowed|it\s+(denies|blocks|drops)\s+it)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(2|two)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "rule 5 is for the admin laptop, but which port? And is there an earlier match?"

[[check.items]]
label = "4. Office PC to file server, 445"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(allow(ed|s)?|permit(ted|s)?|accept(ed|s)?)(\s+(it|the\s+connection|the\s+traffic))?|let\s+through|gets\s+through)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(4|four)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "find the first rule naming the file server."

[[check.items]]
label = "5. Guest Wi-Fi phone to file server, 445"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(den(y|ied|ies)|block(ed|s)?|drop(ped|s)?|reject(ed|s)?|refuse(d|s)?)(\s+(it|the\s+connection|the\s+traffic))?|not\s+allowed|it\s+(denies|blocks|drops)\s+it)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(6|six)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the guest Wi-Fi isn't part of the office, so does rule 4 fit?"

[[check.items]]
label = "6. IT admin laptop to web server, 22"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(allow(ed|s)?|permit(ted|s)?|accept(ed|s)?)(\s+(it|the\s+connection|the\s+traffic))?|let\s+through|gets\s+through)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(5|five)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "rule 1 names the web server, but on which port?"

[[check.items]]
label = "Rule that decides connection 3"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((rule\s*(number\s+|no\.?\s*|#\s*)?)?(2|two)(\s*[,(—-]?\s*(the\s+)?deny(\s+rule)?\)?)?|second(\s+rule)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the first rule that fits on source, destination and port."

[[check.items]]
label = "Stretch: the remote desktop port"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((tcp\s+)?port\s+|tcp\s*/\s*|tcp\s+)?3389(\s*/\s*tcp)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "look back at the port table in Ports and protocols."
optional = true
+++
# Project: read Larkspur's firewall

## Concept

This is the chapter's project. There's no new idea in it. Tom has asked you to check what Larkspur's main firewall does with six connections.

## Example

One connection on a school's firewall:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | staff | grades server | 443 | allow |
| 2 | any | any | any | deny |

A student laptop connects to the grades server on port 443. Rule 1 needs "staff", so it doesn't fit; rule 2 does.

| Box | Answer |
|---|---|
| Student laptop to grades server, 443 | deny |

## Try it

Larkspur's main firewall, read top to bottom, first match wins:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | any | web server (DMZ) | 443 | allow |
| 2 | any | any | 3389 | deny |
| 3 | office | dispatch server | 443 | allow |
| 4 | office | file server | 445 | allow |
| 5 | IT admin laptop | any | 22 | allow |
| 6 | guest Wi-Fi | office network | any | deny |
| 7 | office | internet | 443 | allow |
| 8 | any | any | any | deny |

The **office** is the staff network, where office PCs and the IT admin laptop sit. The guest Wi-Fi is a separate zone, not part of the office.

For each connection, type allow or deny:

1. Internet to the web server, port 443
2. Internet to the dispatch server, port 443
3. IT admin laptop to the dispatch server, port 3389
4. An office PC to the file server, port 445
5. A phone on guest Wi-Fi to the file server, port 445
6. IT admin laptop to the web server, port 22

Then type the number of the rule that decides connection 3.

**Stretch goal:** which port in the list is the one used for remote desktop? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each connection, start again at rule 1 and test source, destination and port together. "any" fits everything, and the guest Wi-Fi is not "office".

## Check

Seven required boxes and one stretch, each matched on its own, ignoring capitals. allow also accepts allowed, permit, permitted, accept, accepted; deny also accepts denied, blocked, block, dropped, rejected, refused; each may be followed by "by rule N" (the deciding rule) or a short reason:

- 1: allow (rule 1);
- 2: deny (rule 8: rule 3 is for the office only);
- 3: deny (rule 2, before rule 5, which is port 22 only);
- 4: allow (rule 4);
- 5: deny (rule 6: guest Wi-Fi isn't the office, so rule 4 doesn't fit);
- 6: allow (rule 5);
- the rule that decides 3: 2 (also rule 2, two);
- stretch: 3389 (also port 3389).

It draws on: Ports and protocols; Firewalls and rules; Read a rule list; and Segmentation: zones in a network.
