+++
key = "who-patches-what"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(larkspur(\s+freight)?([’']s\s+it(\s+team)?)?(\s*\(?(the\s+)?customer\)?)?|(the\s+)?customer|us|we|tom|it\s+team|larkspur[’']s\s+(it|it\s+team|it\s+staff))(\s+(does|do|itself|install(s)?\s+it|patch(es)?\s+(it|them)|manage(s)?\s+(it|them)|is\s+responsible))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "find the operating system row, then the IaaS column."
+++
# Who patches what

## Concept

A **patch** (security update) fixes a known weakness. Someone has to install patches at every layer, so walk the layers from the bottom:

| Layer | IaaS | PaaS | SaaS |
|---|---|---|---|
| buildings, hardware | provider | provider | provider |
| operating system | customer | provider | provider |
| platform, runtime | customer | provider | provider |
| application | customer | customer | provider |
| data, users, settings | customer | customer | customer |

Find the layer, then the column for the service model. That tells you whose job the patch is.

## Example

A vet clinic deploys its booking code to a PaaS platform. A security fix comes out for the operating system the platform runs on.

In the PaaS column, the operating system row says provider: the **provider** installs it, and the clinic does nothing.

## Try it

Larkspur rents virtual servers (IaaS) for its warehouse system and installs everything on them itself. A security update comes out for the servers' operating system.

Who installs it? Type who, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must name Larkspur (also accepted, ignoring capitals: Larkspur Freight, the customer, customer, us, we, Tom, Larkspur's IT team, It's Larkspur, and a short reason after it). The provider fails: that's the Example's PaaS case; with IaaS the operating system is the customer's.
