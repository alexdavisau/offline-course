+++
key = "onboard-the-vendor"
work_area = "answer"
project = true
builds_on = ["vendor-selection", "agreement-types", "sla-maths", "vendor-monitoring", "privacy-rights", "legal-hold-and-retention"]

[check]
type = "answers"

[[check.items]]
label = "The document Rosa sent the three firms"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(rfqs?|requests?\s+for\s+(a\s+)?(quotes?|quotations?)(\s*\(rfqs?\))?|quot(e|ation)\s+requests?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|kelvin|rosa[’']?s|only|prices?|just)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?(rfps?|rfis?|eois?|tenders?|rfts?|(requests?\s+for\s+(proposals?|information|tenders?)))(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "the specification was finished. What was left for the firms to tell her?"

[[check.items]]
label = "What clause 4 calls for, for each depot"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((separate|own|depot)\s+)?(sows?|statements?\s+of\s+work(\s*\(sow\))?|work\s+orders?)(\s+(for|per)\s+((each|every|the)\s+)?depot)?(\s+under\s+(the\s+)?(msa|master(\s+services)?\s+(terms|agreement)|these\s+terms))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?(msas?|slas?|contracts?|ndas?|mous?|master\s+(services\s+)?agreements?)(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "clause 4 sits under the master terms. What covers one piece of work under them?"

[[check.items]]
label = "Downtime clause 7 allows a month, in minutes"
match = "number"
expected = "216"
hint = "turn the month clause 7 counts into minutes, then take the share that may be down."

[[check.items]]
label = "Credit owed for the pilot, as a percentage of its fee"
match = "number"
expected = "10"
hint = "check each outage against clause 7's notice rule before you add them up."

[[check.items]]
label = "The kind of clause Kelvin Bay wants struck"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((clause\s+9[\s,:—–-]+)?(the\s+|a\s+)?(right[\s-]+to[\s-]+audit(\s+clause)?|audit\s+(rights?(\s+clause)?|clause)|right[\s-]+to[\s-]+inspect(ion)?(\s+clause)?|right\s+of\s+(audit|inspection)(\s+clause)?|inspection\s+(rights?|clause)))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?((compliance\s+)?attestations?|ndas?|slas?|questionnaires?|certificat(e|ion)s?|audit\s+reports?|msas?|sows?|right\s+to\s+be\s+forgotten)(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "clause 9 lets Larkspur do something to Kelvin Bay. What is that right called?"

[[check.items]]
label = "Kelvin Bay's privacy role under clause 11"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((larkspur[’']?s\s+)?(data\s+)?processor(\s+only)?(\s+acting\s+on\s+(larkspur[’']?s\s+)?instructions)?(\s+(for|under|of)\s+(clause\s+11|the\s+calls|the\s+on[\s-]call\s+(list|calls)|larkspur([’']?s\s+data)?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|only|for|on|acting|just)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?((joint\s+|data\s+)?controllers?|sub-?processors?|(data\s+)?owners?|custodians?)(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "who decides how the on-call list and recordings are used, as clause 11 is drafted?"

[[check.items]]
label = "Kelvin Bay's role for training its software"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((a\s+|the\s+|an\s+)?(independent\s+)?(data\s+)?controller(\s+in\s+its\s+own\s+right)?(\s+(for|of)\s+((that|this|the|its)\s+)?(own\s+)?(use|training|purpose|recordings|software)(\s+\w+)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|for|it|deciding|using)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?((data\s+)?processors?|joint\s+controllers?|co-?controllers?|sub-?processors?|(data\s+)?owners?|independent\s+processors?)(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "Larkspur never asked for that use. Who chose it?"

[[check.items]]
label = "What Larkspur must put on 21 October's records"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((put|place|apply|issue)\s+(a\s+|the\s+)?)?((legal|litigation)\s+holds?(\s+notices?)?(\s+(on|over|for|covering)\s+(them|it|those|everything|all\s+of\s+them|all\s+(the\s+)?records(\s+from\s+21\s+october)?|((the|those|its|all(\s+the)?)\s+)?((21\s+october([’']s)?|october[’']s|brisbane[’']s|that\s+day[’']s|kelvin\s+bay[’']s)\s+)?(records?|readings?|calls?|call\s+recordings?|recordings?|data|files|copies|logs?)(\s+and\s+(the\s+)?(records?|readings?|calls?|call\s+recordings?|recordings?|data))?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|including|incl|kelvin|hollin|telling|told|tell|to)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?(retention(\s+polic(y|ies))?|backups?|archives?|e-?discovery|deletion|(processing\s+)?restriction)(\P{L}.*)?|\s*\(\s*((to\s+)?stop(s|ping)?\s+(the\s+)?(90[\s-]day\s+)?deletion|(before|despite)\s+(the\s+)?90[\s-]day\s+deletion|hollin\s+may\s+sue|tell(ing)?\s+kelvin\s+bay|including\s+kelvin\s+bay[’']?s\s+copies)\s*\)|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "Hollin may sue. What stops routine deletion of what a case may need?"

[[check.items]]
label = "Stretch: the term for what Kelvin Bay offers instead"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((independent|third[\s-]party|external|compliance|yearly|annual|outside)\s+)*(attestations?(\s+reports?)?|(audit|auditor[’']?s)\s+reports?(\s+and\s+(a\s+|an\s+|its\s+|their\s+)?certificat(e|ion)s?)?|certificat(e|ion)s?(\s+and\s+(an?\s+|its\s+)?(independent\s+)?(audit|auditor[’']?s)\s+reports?)?|(independent|third[\s-]party|external)\s+reports?))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|(\s*[,;—–]\s*|\s+-+\s*)not\s+(a\s+|an\s+|the\s+)?(right\s+to\s+audit|audit\s+rights?|questionnaires?|acknowledg(e)?ments?|ndas?|slas?|self-?assessments?|vendor\s+assessments?)(\P{L}.*)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "an outside party's report or certificate on the vendor's controls. What does the exam call it?"
+++
# Project: onboard the vendor

## Concept

This is the chapter's project. There's no new idea in it. Larkspur is taking on a vendor to watch the medicine bays' sensors around the clock and ring a depot's on-call person when a bay drifts out of range. Rosa is running the onboarding, and wants your read on the papers before she signs.

## Example

One box from a library's onboarding of a book-delivery firm:

> The firm's terms promise deliveries on 98% of school days in each 50-day term.

| Box | Answer |
|---|---|
| Days the terms allow to be missed each term | 1 |

50 × (1 − 0.98) = 50 × 0.02 = 1 day. Read each paper for what it commits each side to, then for what it leaves out.

## Try it

The papers, as of Tuesday 3 November.

**How the vendor was chosen.** Rosa sent her finished specification (sensor feeds from all five depots, a watch every hour of the year, a call to the depot within 10 minutes of a drift) to three firms. She asked each only for its price per depot per month. Kelvin Bay Monitoring (`kelvinbay.example`) came in lowest, and ran a pilot at Brisbane from 2 to 31 October.

**Rosa's draft master terms**, four of their clauses:

> **Clause 4.** Each depot's set-up is agreed in its own document under these terms, giving the work, the dates and the price.
>
> **Clause 7.** The watch service is available 99.5% of each month, counted as 30 days. Planned work is left out only when announced 5 or more days ahead. In any month below 99.5%, 10% of that month's fee is credited; below 99.3%, 25%.
>
> **Clause 9.** Larkspur, or an auditor it chooses, may inspect Kelvin Bay's controls and records on 10 days' notice.
>
> **Clause 11.** To make its calls, Kelvin Bay holds Larkspur's on-call list (names and mobile numbers) and records each call, and uses both only as Larkspur instructs.

**Kelvin Bay's reply:**

> Strike clause 9: we don't take customer audits. Instead, we'll send our yearly independent auditor's report and our certificate from an accredited certification body.
>
> On clause 11: we'd also like to use the call recordings from all our customers to train our own call-handling software.
>
> Under our standard terms, readings and call recordings are deleted after 90 days.

**The pilot's report, from Kelvin Bay** (the pilot was billed under clause 7):

```
KELVIN BAY: BRISBANE PILOT
2 to 31 October
 9 Oct  outage           95 min
14 Oct  planned work     90 min
        (announced 7 Oct)
21 Oct  outage           70 min
28 Oct  urgent patch     60 min
        (announced 2 hours
        before)
Availability 99.6%: SLA met
```

**Hollin's lawyers** wrote yesterday: a shipment of its medicines spoiled in Brisbane's cold room on 21 October, during the outage, and they may sue Larkspur. Kelvin Bay holds that day's readings and its calls to Brisbane.

Fill in the boxes:

1. the kind of document Rosa sent the three firms;
2. the kind of document clause 4 calls for, for each depot;
3. the downtime clause 7 allows a month, in minutes;
4. the credit owed for the pilot, as a percentage of its fee;
5. the kind of clause Kelvin Bay wants struck;
6. Kelvin Bay's privacy role under clause 11, as drafted;
7. its role for training its own software;
8. what Larkspur must put on 21 October's readings and calls.

**Stretch goal:** the exam's term for what Kelvin Bay offers in place of clause 9. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Don't take the pilot report's last line on trust: count its outages against clause 7 yourself. For the roles, ask who decided each use of the recordings.

## Check

| Box | Accepted, ignoring capitals |
|---|---|
| Document sent | RFQ, request for quote, request for quotation, an RFQ, a quote request |
| Clause 4 | SOW, statement of work, a separate SOW for each depot, a SOW under the MSA, work order |
| Allowed downtime | 216, 216 minutes |
| Pilot credit | 10, 10% |
| Struck clause | right to audit, right-to-audit clause, audit clause, audit rights (clause), right to inspect |
| Clause 11 role | processor, data processor, the processor, Larkspur's processor, processor only |
| Training role | controller, data controller, a controller for training, an independent controller |
| 21 October | legal hold, a legal hold, litigation hold, put a legal hold on them, a legal hold notice, legal hold, to stop the deletion, legal hold, Hollin may sue (the reason isn't marked) |
| Stretch | attestation, compliance attestation, audit report, independent auditor's report, certification, certificate |

Each word box also takes a short lead-in such as "It's" and a reason after it.

Document sent: the specification was finished and only prices were asked for, so it's an **RFQ**. RFP fails: Rosa asked for no approach. RFI, EOI and tender fail too.

Clause 4: one piece of work under master terms is a **SOW**. MSA fails (that's the terms themselves), and so do SLA and "contract".

Allowed downtime: 30 × 24 × 60 = 43,200 minutes, × (1 − 0.995) = 43,200 × 0.005 = 216. 43.2 fails (99.9%'s figure), 223.2 (a 31-day month), 2628 (a 365-day year), 42984 (the time up), 432 (0.01 used for 99.5%) and 3.6 (hours).

Pilot credit: the planned work on 14 October was announced a week ahead, so clause 7 leaves it out. The urgent patch was announced 2 hours ahead, not 5 days, so clause 7 counts it. 95 + 70 + 60 = 225 minutes, more than the 216 allowed: (43,200 − 225) ÷ 43,200 = 99.479%, below 99.5% but not below 99.3%, so **10%** of the fee is credited. 0 fails: that's Kelvin Bay's "SLA met", which leaves the patch out (165 minutes, 99.618%). 25 fails: counting the announced planned work too (315 minutes, 99.271%). 5 and 100 fail.

Struck clause: letting Larkspur inspect Kelvin Bay is a **right to audit**. "Audit rights" and "right to inspect" pass, as the same clause. Attestation fails (that's what Kelvin Bay offers instead), and so do NDA, SLA, questionnaire and "clause 9" alone.

Clause 11 role: Kelvin Bay holds the staff list and recordings and uses them only as Larkspur instructs, so it's Larkspur's **processor**. Controller, subprocessor, owner and custodian fail.

Training role: Larkspur never asked for the training; Kelvin Bay chose that purpose, so for that use it would be a **controller**. Processor, joint controller (Larkspur takes no part in deciding it), subprocessor and owner fail. Rosa can refuse the use or agree to it on terms; either way, the role follows the purpose.

21 October: a likely lawsuit calls for a **legal hold**, which beats Kelvin Bay's 90-day deletion for the records it covers. Larkspur must tell Kelvin Bay, which deletes only as Larkspur instructs. Retention, retention policy, processing restriction, backup, archive, e-discovery and "hold" alone fail.

Stretch: an independent auditor's report or certificate is a **compliance attestation**. Both "audit report" and "certification" pass: under the exam's wording each is an independent party attesting to the vendor's controls, and here Kelvin Bay offers one of each, the certificate from an accredited certification body. Right to audit, questionnaire, acknowledgement, NDA and "report" alone fail.

It draws on: **Choosing a supplier**, **Agreement types**, **SLA maths**, **Watching your vendors**, **Privacy rights** and **Legal holds and retention**.
