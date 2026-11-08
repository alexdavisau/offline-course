+++
key = "architecture-review"
work_area = "answer"
project = true
builds_on = ["cloud-architecture", "infrastructure-as-code", "on-prem-ot-air-gap", "logical-and-physical-segmentation", "technical-considerations", "business-considerations"]

[check]
type = "answers"

[[check.items]]
label = "The cloud model for the code each reading starts"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(serverless(\s+(functions?|computing|architecture|model|code|cloud))?|(faas|functions?[\s-]+as[\s-]+a[\s-]+service)(\s+\(faas\))?|serverless\s+\(faas\)|serverless\s+or\s+faas|faas\s+or\s+serverless)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "does anything of it run between readings?"

[[check.items]]
label = "The sensors' segmentation"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((physical(\s+(segmentation|separation|isolation|segment|network\s+segmentation))?|physically\s+(segmented|separated|separate|isolated))(\s*[,;:]\s*(own|separate|dedicated|its|their|one)\b[^\n]*)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what would have to go wrong for an office device to reach a sensor: a setting, or a cable?"

[[check.items]]
label = "The line that lets anyone read the store (its number)"
match = "number"
expected = "4"
hint = "look for the line that says who may read, and what its value means."

[[check.items]]
label = "The business consideration the backups break"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((data[\s-]+)?sovereignty(\s+(requirements?|rules?|clauses?))?|(data[\s-]+)?residency(\s+(requirements?|rules?|clauses?))?|(data[\s-]+)?locali[sz]ation(\s+(requirements?|rules?|clauses?))?|(data\s+)?(sovereignty|residency)\s+(and|or|/)\s+(data\s+)?(sovereignty|residency)|(data\s+)?(sovereignty|residency)/(data\s+)?(sovereignty|residency))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "read clause 14, then ask what changes when data is stored in another country."

[[check.items]]
label = "Who installs the dashboard's fixes"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(larkspur(\s+freight)?([’']s)?(\s+(it|it\s+team|it\s+staff|it\s+department|platform\s+team|security\s+team|team|staff|itself|engineers?))?|larkspur(\s+freight)?[’']s\s+(own\s+)?(it(\s+(team|staff|department))?|platform\s+(engineer|team)|security\s+team|team|staff|engineers?)|(it[’']s\s+)?(us|we(\s+do)?|ourselves|our\s+(own\s+)?(it\s+team|team|it|platform\s+team|engineers?))|sam(\s+whitlock)?(\s+(at|for|from)\s+larkspur(\s+freight)?)?|sam,?\s+larkspur[’']s\s+platform\s+engineer|(larkspur[’']s\s+)?platform\s+engineer(\s+sam)?|only\s+larkspur(\s+freight)?|larkspur(\s+freight)?\s+(only|alone|themselves|itself\s+alone)|(the\s+)?(internal\s+|in[\s-]house\s+)?it(\s+(team|staff|department))?|in[\s-]house(\s+(it|team|staff|it\s+team))?|our\s+own\s+(staff|people|team|it)|larkspur[’']s\s+(internal\s+it|in[\s-]house\s+it|sysadmins?|admins?|system\s+administrators?)|hugo(\s+brandt)?([’']s\s+(it\s+)?team)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the provider's support covers its own console, not what customers add to it. Who added the plug-in?"

[[check.items]]
label = "Stretch: the CIA property a hub update risks"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(availability(\s+of\s+(the\s+)?(readings|alarms|monitoring|sensors|hub|hubs|bays|system))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "read the hub's line again: what else does it do, and what happens to that while it restarts?"
optional = true
+++
# Project: architecture review

## Concept

This is the chapter's project. There's no new idea in it. Sam has drafted the design for monitoring Hollin's medicines at every depot, and Tom wants your review before it goes to Hollin's auditor.

## Example

One line from a vet clinic's design, and one box of its review:

> Bookings: the same app runs at two cloud providers at once; if one fails, the other takes every booking.

| Box | Answer |
|---|---|
| The cloud model | multicloud |

Two providers at once: more resilience, and two sets of accounts and settings to keep in line. Read each line of the design for what it says about how the thing is built, then for what it puts at risk.

## Try it

Sam's draft, as of 3 November:

```
COLD-CHAIN MONITORING (draft 2)
Sensors   wired, one per medicine
          bay, at all five depots
Network   one switch per comms
          cupboard, for sensors
          only; its uplink goes
          through firewall port 7
Readings  each starts a few lines
          of code at the provider,
          which store it and stop;
          billed per run
Storage   built from readings.iac
Backups   nightly, to a backup firm's
          data centre in Auckland
          (half an Australian
          site's price)
Dashboard a community-built plug-in
          added to the provider's
          console; the provider's
          support excludes plug-ins
Hubs      each depot's hub also
          sounds the bay alarms; a
          firmware update stops the
          hub for about 20 minutes
```

Hollin's contract, clause 14: "Hollin's data is stored only in Australia."

`readings.iac` (the number at the start of each line is its line number):

```
 1 store "readings" {
 2   location   = "australia"
 3   encryption = "on"
 4   read_by    = ["*"]
 5   write_by   = ["reading-fn"]
 6   versioning = false
 7   log_reads  = true
 8   keep_days  = 400
 9   owner      = "sam"
10 }
```

Fill in the boxes:

1. the cloud model for the code each reading starts;
2. the kind of segmentation the sensors have;
3. the line of `readings.iac` that lets anyone read the store (its number on its own, a whole number);
4. the business consideration the backups break;
5. who must install the dashboard's security fixes.

**Stretch goal:** stopping a hub for an update puts one part of the CIA triad at risk. Which? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the network, ask what would have to go wrong for an office device to reach a sensor. For the storage, more than one line is weak, but only one says who may read.

## Check

Five required boxes and one stretch, each matched on its own, ignoring capitals; each answer may have a lead-in (it's, the, a) and a short reason after it (after punctuation, or after a word such as because, since or not):

- the cloud model: serverless (also serverless functions, serverless computing, serverless architecture, FaaS, functions as a service); microservices, containers, multicloud, PaaS and a bare "functions" fail (the code runs per reading and stops; nothing keeps running between readings);
- the segmentation: physical (also physical segmentation, separation or isolation, physically segmented, separated or isolated, and a short note after a comma such as "physical, own switches"); logical, VLAN, an air gap (firewall port 7 links them) and "physical and logical" fail;
- the line: 4, as a number (4, four): `read_by = ["*"]`, the wildcard, lets anyone read; 6 (versioning off, a different weakness), 3 and 5 (the lines above and below) fail;
- the backups: data sovereignty (also sovereignty, data residency, residency, data localisation, the data residency requirement or requirements, data sovereignty rules): residency is where the data sits, which clause 14 fixes, and sovereignty is whose laws reach it, which the Auckland data centre changes; classification, compliance, cost, ownership, risk, "the contract" and "data location" (a data-handling term, not this consideration) fail;
- who patches: Larkspur (also only Larkspur, Larkspur alone, Larkspur Freight, Larkspur's IT team, staff, internal IT or sysadmins, the IT team, in-house, us, we, our IT team, our own staff, Sam, Sam Whitlock, Larkspur's platform engineer, Hugo or Hugo's team); the vendor, the vendor's IT team, the community, the community's maintainers, the plug-in's authors, the open-source project, the provider, the provider's support, nobody and "Larkspur and the community" fail: the provider's support stops at its own console, the plug-in's community publishes fixes, and only Larkspur, which added the plug-in, installs them;
- stretch: availability (also the availability of the alarms or readings); safety, integrity, confidentiality and "availability and safety" fail, as the box asks for one part of the CIA triad.

It draws on: Cloud architecture; Infrastructure as code; On-premises, OT and air gaps; Logical and physical segmentation; Technical considerations; and Business considerations.
