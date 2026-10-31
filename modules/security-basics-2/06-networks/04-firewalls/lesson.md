+++
key = "firewalls"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it\s+)?(gets\s+|will\s+be\s+)?(den(y|ied|ies)|block(ed|s)?|drop(ped|s)?|reject(ed|s)?|refuse(d|s)?)(\s+(it|the\s+connection|the\s+traffic))?|not\s+allowed|it\s+(denies|blocks|drops)\s+it)((\s+(by|at|under|on|from)|\s*[,(—–-])\s*rule\s+(2|two)(\s+(matches|applies|decides|wins))?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "does rule 1 match? Check the port as well as the destination."
+++
# Firewalls and rules

## Concept

A **firewall** sits between networks and decides, for each connection, whether to allow it or deny it. It follows a list of **rules**. Each rule names:

- the **source**: where the connection comes from;
- the **destination**: where it's going;
- the **port** (newer firewalls can also match the application);
- the **action**: allow or deny.

Most firewalls read the rules **top to bottom**, and the **first rule that matches wins**: it stops reading there. A rule matches only when the source, destination and port all fit.

The last rule is usually "deny everything". This is **default deny**: anything no earlier rule allows is refused.

## Example

A library's firewall has two rules:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | any | catalogue server | 80 | allow |
| 2 | any | any | any | deny |

A connection to the catalogue server on port 80 fits rule 1, so it's **allowed**, and rule 2 is never read.

## Try it

Larkspur's firewall in front of its web server has two rules:

| Rule | From | To | Port | Action |
|---|---|---|---|---|
| 1 | any | web server | 443 | allow |
| 2 | any | any | any | deny |

Someone on the internet connects to the web server on port 22. What does the firewall do with it?

Type allow or deny, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be deny (also accepted, ignoring capitals: denied, blocked, block, dropped, rejected, refused, It's denied, denied by rule 2, and a short reason after it). allow fails: rule 1 needs port 443, so it doesn't match port 22, and rule 2 denies everything else.
