+++
key = "who-secures-what"
work_area = "answer"
project = true
builds_on = ["zero-trust", "cloud-characteristics", "service-models", "deployment-models", "shared-responsibility", "who-patches-what"]

[check]
type = "answers"

[[check.items]]
label = "Service A's model"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(iaas|infrastructure[\s-]as[\s-]a[\s-]service(\s+\(?iaas\)?)?)(\s+(model|service))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Larkspur installs the operating system itself."

[[check.items]]
label = "Service B's model"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(paas|platform[\s-]as[\s-]a[\s-]service(\s+\(?paas\)?)?)(\s+(model|service|platform))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "Larkspur brings code; the provider runs what's beneath it."

[[check.items]]
label = "Who patches A's operating system"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(larkspur(\s+freight)?([’']s\s+it(\s+team)?)?(\s*\(?(the\s+)?customer\)?)?|(the\s+)?customer|us|we|tom|it\s+team|larkspur[’']s\s+(it|it\s+team|it\s+staff))(\s+(does|do|itself|install(s)?\s+it|patch(es)?\s+(it|them)|manage(s)?\s+(it|them)|is\s+responsible))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the operating system row, IaaS column."

[[check.items]]
label = "Who patches the servers under C"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((cloud|payroll|saas|service)\s+)?(provider|vendor|supplier|company)|the\s+payroll\s+company|payroll\s+company)(\s+(does|do|itself|install(s)?\s+it|patch(es)?\s+(it|them)|manage(s)?\s+(it|them)|is\s+responsible))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "in SaaS, who runs everything beneath the app?"

[[check.items]]
label = "Who manages C's user logins"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(larkspur(\s+freight)?([’']s\s+it(\s+team)?)?(\s*\(?(the\s+)?customer\)?)?|(the\s+)?customer|us|we|tom|it\s+team|larkspur[’']s\s+(it|it\s+team|it\s+staff))(\s+(does|do|itself|install(s)?\s+it|patch(es)?\s+(it|them)|manage(s)?\s+(it|them)|is\s+responsible))?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "who can sign in is never handed over, whatever the model."

[[check.items]]
label = "Larkspur's deployment model overall"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(hybrid(\s+cloud)?(\s+model)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "cloud services and Larkspur's own data centre, connected."

[[check.items]]
label = "Stretch: the idea behind Tom's checks"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(zero[\s-]?trust(\s+(model|architecture|security))?|zt|never\s+trust,?\s+always\s+verify)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "being inside the office earns nothing."
optional = true
+++
# Project: who secures what

## Concept

This is the chapter's project. There's no new idea in it. Tom is writing down who looks after each of Larkspur's cloud services. You'll fill in his table.

## Example

One line from a library's table:

The library's catalogue is a finished web app run by a supplier; staff only sign in.

| Box | Answer |
|---|---|
| Catalogue's model | SaaS |

Decide the model first. Then the responsibility table in **Who patches what** answers the rest.

## Try it

Larkspur's services:

- **Service A**: the warehouse system, on virtual servers Larkspur rents. Larkspur installs the operating system and everything above it.
- **Service B**: the back end of the drivers' delivery app, which Larkspur's developers deploy to a provider's managed platform. The provider runs the servers and operating system.
- **Service C**: the payroll app, which staff simply sign in to.
- Payroll records are also kept in Larkspur's own data centre, connected to the cloud services.

Fill in the boxes: the service models of A and B, who patches A's operating system, who patches the servers under C, who manages C's user logins, and Larkspur's deployment model overall.

**Stretch goal:** Tom wants a request from inside the office to prove who is asking and from which device, just like one from outside. Which idea is that? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Some things stay with the customer whatever the model: think about which of the boxes those are before you look at the table.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each answer may be followed by a short reason:

- A's model: IaaS (also infrastructure as a service);
- B's model: PaaS (also platform as a service);
- who patches A's operating system: Larkspur (also the customer, us, we, Tom, Larkspur's IT team);
- who patches the servers under C: the provider (also provider, cloud provider, payroll provider, vendor, supplier, the payroll company);
- who manages C's user logins: Larkspur (as above);
- the deployment model: hybrid (also hybrid cloud);
- stretch: zero trust (also zero-trust, ZT, never trust always verify).

It draws on: Zero trust; What makes it a cloud; IaaS, PaaS and SaaS; Public, private, community and hybrid; Who secures what in the cloud; and Who patches what.
