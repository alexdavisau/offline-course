+++
key = "threat-actors"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((malicious\s+|disgruntled\s+|former\s+)?insider(\s+threat)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what matters is where his way in came from: access Larkspur itself gave him."
+++
# Who attacks, and why

## Concept

A **threat actor** is whoever is behind an attack. Knowing who is likely helps decide what to defend:

| Actor | Usually wants |
|---|---|
| **Cybercriminals** | money: ransom, fraud, stolen data to sell |
| **Nation-states** | spying or disruption, with time and skill |
| **Hacktivists** | to publicise a cause, often by defacing or leaking |
| **Insiders** | people with legitimate access, now or in the past (staff, contractors), who misuse it on purpose or by carelessness |
| **Opportunists** | an easy target, found by chance with ready-made tools |

## Example

A group angry about a council's plan to close a park replaces the council's home page with a protest message. They take no money and steal no data.

Attacking to publicise a cause: these are **hacktivists**.

## Try it

A former Larkspur contractor with a grudge uses a login nobody closed when he left, and deletes files from the file server. Which type of threat actor is he?

Type the type, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be insider (also accepted, ignoring capitals: an insider, insider threat, malicious insider, former insider, It's an insider, and a short reason after it). Hacktivist fails: that's the Example's park protesters; he has no cause, only a grudge and his old access. Cybercriminal and opportunist fail: he used access Larkspur gave him.
