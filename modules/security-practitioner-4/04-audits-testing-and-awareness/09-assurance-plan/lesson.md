+++
key = "assurance-plan"
work_area = "answer"
project = true
builds_on = ["audit-evidence", "audit-scope-and-types", "pen-test-environments", "reconnaissance", "functional-and-behavioural-tests", "awareness-programme", "measure-awareness"]

[check]
type = "answers"

[[check.items]]
label = "The environment January's brief sets up"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((an?\s+|the\s+)?(unknown([\s-]+environment)?([\s-]+(test|testing|pen\s*test|penetration\s+test))?(\s*\(\s*black[\s-]?box\s*\)|\s*[,;/]\s*(a\s+)?black[\s-]?box([\s-]+(test|testing|pen\s*test|penetration\s+test))?)?|black[\s-]?box([\s-]+(test|testing|pen\s*test|penetration\s+test))?|zero[\s-]+knowledge([\s-]+(test|testing|pen\s*test|penetration\s+test))?))((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+|(\s*[,;:—–]\s*|\s+-+\s*)(they|they[’']re|they[’']ve|they[’']ll|it|it[’']s|its|she|he|we|you|nothing|nobody|no\s+one|none|neither|only|each|against|this|that|there)\b(\P{L}.*)?)?'''
hint = "the booking site's address is on every invoice. Does it tell the testers anything an outsider couldn't find?"

[[check.items]]
label = "The kind of reconnaissance in steps 1, 2, 3 and 5"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(((they[’']?re|they\s+are|all|it[’']?s\s+all)\s+)?(all\s+)?(the\s+)?(passive([\s-]+(recon(naissance)?|osint))?(\s*\(\s*osint\s*\)|\s*[,;:—–-]\s*osint)?|osint|open[\s-]source\s+intelligence(\s*\(\s*osint\s*\))?))((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+|(\s*[,;:—–]\s*|\s+-+\s*)(they|they[’']re|they[’']ve|they[’']ll|it|it[’']s|its|she|he|we|you|nothing|nobody|no\s+one|none|neither|only|each|against|this|that|there)\b(\P{L}.*)?)?'''
hint = "for each of those steps, ask whether anything reaches Larkspur's systems or staff."

[[check.items]]
label = "The step that breaks week one's rule (its number)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((step\s+|line\s+|number\s+|no\.?\s*|#\s*)?(4|four)(\s*[,;:—–(-]?\s*(connecting\s+to\s+(booking[’']?s\s+|the\s+)?web\s+server|(the\s+)?banner(\s+grab(bing)?)?|(reading|recording|grabbing)\s+the\s+banner)\)?)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "one step sends something to a Larkspur system and reads what comes back."

[[check.items]]
label = "The reference source Tom's note follows"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?diamond(\s+model)?(\s+of\s+intrusion\s+analysis)?(\s*\(\s*pivoting(\s+between\s+corners)?\s*\))?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the note moves from one side of the attack to the next. Which source links four sides like that?"

[[check.items]]
label = "The part Tom's note still leaves blank"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(adversary|attacker)((\s+corner)|[’']?s\s+corner)?|who(\s+is|[’']s)?\s+behind\s+it)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+|(\s*[,;:—–]\s*|\s+-+\s*)(they|they[’']re|they[’']ve|they[’']ll|it|it[’']s|its|she|he|we|you|nothing|nobody|no\s+one|none|neither|only|each|against|this|that|there)\b(\P{L}.*)?)?'''
hint = "the note names the targets, the trick and the servers. What's left?"

[[check.items]]
label = "The type of training planned for the nine"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((one[\s-]to[\s-]one\s+)?(corrective|remedial)(\s+(training|sessions?|coaching))?(\s*[,;(]?\s*one[\s-]to[\s-]one\)?)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+|(\s*[,;:—–]\s*|\s+-+\s*)(they|they[’']re|they[’']ve|they[’']ll|it|it[’']s|its|she|he|we|you|nothing|nobody|no\s+one|none|neither|only|each|against|this|that|there)\b(\P{L}.*)?)?'''
hint = "why these nine, and not everyone in their teams?"

[[check.items]]
label = "October's report rate, as a percentage"
match = "number"
expected = "35"
hint = "the base is everyone the round was sent to, not those who opened it."

[[check.items]]
label = "The engagement type of Rosa's January task"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((a\s+|the\s+)?gap\s+(analysis|assessment)(\s+(against|of)\s+(hollin[’']?s\s+)?(the\s+)?(new\s+)?(schedule|contract|32\s+controls|controls)|\s*\(\s*against\s+(hollin[’']?s\s+|the\s+)?(new\s+)?(schedule|contract|32\s+controls|controls)\s*\))?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+|(\s*[,;:—–]\s*|\s+-+\s*)(they|they[’']re|they[’']ve|they[’']ll|it|it[’']s|its|she|he|we|you|nothing|nobody|no\s+one|none|neither|only|each|against|this|that|there)\b(\P{L}.*)?)?'''
hint = "the schedule is a requirement, and her result is a list. Of what?"

[[check.items]]
label = "Stretch: the kind of test Sam runs in March"
match = "regex"
optional = true
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((a\s+|the\s+)?functional(\s+(test|testing))?(\s+(test|testing))?(\s+of\s+the\s+(firewall(\s+rule)?|rule))?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "one control, one condition, and a clear pass or fail."
+++
# Project: the assurance plan

## Concept

This is the chapter's project. There's no new idea in it. Tom has drafted Larkspur's assurance plan for next year: the tests, audits and training it will run, and what this year's results say. It goes to the audit committee, two of Larkspur's directors, on Friday, and he wants your read first.

## Example

One box from a sports club's plan:

> June: each team's coach scores their own team's handling of members' details, 1 to 5, on the club's checklist.

| Box | Answer |
|---|---|
| The engagement type | self-assessment |

Each coach judges their own team. Read each line of a plan for who does the work, what they're told, and what the result will be.

## Try it

Tom's draft, as of Tuesday 3 November.

**1. January: the booking site test.** The security firm will test it under its terms with Larkspur. The draft brief:

> The testers get Larkspur's name and the booking site's address, booking.larkspur-freight.example, which is printed on every invoice. No accounts, no diagrams, no address list.

Week one is passive only. The firm's planned first steps:

```
1 read Larkspur's job ads and
  staff profiles
2 search public certificate logs
  for larkspur-freight.example
3 look up 192.0.2.0/24's holder
  in the address registry
4 connect to booking's web server
  and record its banner
5 read old copies of the site
  in a web archive
```

**2. What this year taught.** Tom's note on Thursday's fake text messages:

> We started from the three people in Lucia's team who got the texts, with a link to a fake parcel-tracking page. From the link's domain, track-parcel.example, we moved to the server hosting it, 198.51.100.61, and from that server to two more lookalike domains, aimed at other freight firms. We still have no idea who is behind it.

**3. Awareness.** The firm's report on October's round of the phishing simulation:

```
OCTOBER ROUND
Sent                     260
Opened                   214
Clicked                   26
Entered a password         9
Reported                  91
First report arrived after
                       5 min
```

Tom's plan: from January, every new starter does the phishing module in the LMS in their first week. Before December, Kenji's finance team gets an hour on fake invoices. And the nine who entered a password in October each retake the phishing module in the LMS, with a short call from their manager.

**4. Assurance for Hollin.** Hollin's new contract schedule, from 1 March, lists 32 controls. In January, Rosa will go through it against what Larkspur has now, and list for Hugo every control Larkspur doesn't yet meet. In February, Hugo will repeat his comparison of the help desk's times with the industry survey of 60 freight firms.

**5. March.** At each depot, Sam will try to open a telnet connection (port 23) from an office PC to the cold-room controllers, which the depot firewall's rules say must be refused.

Fill in the boxes:

1. the environment January's brief sets up;
2. the kind of reconnaissance planned in steps 1, 2, 3 and 5;
3. the step that breaks week one's rule, by its number;
4. the reference source Tom's note follows;
5. the part of that source Tom's note still leaves blank;
6. the type of training planned for the nine;
7. October's report rate, as a percentage (the % sign is optional);
8. the engagement type of Rosa's January task.

**Stretch goal:** the kind of test Sam runs in March. It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Read each plan line for who does the work, what they're told and what reaches Larkspur. For the rate, choose the base before you divide.

## Check

| Box | Accepted, ignoring capitals |
|---|---|
| January's brief | unknown, unknown environment, an unknown environment test, black box, zero knowledge |
| Steps 1, 2, 3 and 5 | passive, passive reconnaissance, passive recon, OSINT |
| The step | 4, four, step 4 |
| Tom's note | diamond, Diamond Model, the Diamond Model of Intrusion Analysis |
| Left blank | adversary, the adversary, attacker, who's behind it |
| The nine | corrective, corrective training, remedial training |
| Report rate | 35, 35% |
| Rosa's task | gap analysis, a gap analysis, gap assessment |
| Stretch | functional, functional testing, a functional test |

Each word box also takes a short lead-in such as "It's", and a reason after "because" (the reason isn't marked). The environment, reconnaissance, blank-part, training and engagement boxes also take a reason after a comma that starts with a word such as "they", "it", "nothing", "only", "each" or "against" ("passive, nothing reaches Larkspur").

January's brief: the testers get only the name and an address anyone can read on an invoice, so they know no more than an outsider: an **unknown environment**. Older material calls it black box. Partially known fails: a public address is no inside knowledge, unlike an account or an internal address range. Known, grey box and white box fail too.

Steps 1, 2, 3 and 5: job ads, certificate logs, the address registry and a web archive are all other parties' records, so nothing reaches Larkspur: **passive**. Active and scanning fail.

The step: **4**. Connecting to booking's server to read its banner reaches Larkspur's system, so it's active, and week one allows passive only. 1, 2, 3 and 5 fail.

Tom's note: it moves from the victims to the capability (the fake page), to the infrastructure (the domain and the server) and on to more infrastructure, pivoting between corners: the **Diamond Model**. The Kill Chain fails: the note follows links, not stages. ATT&CK fails: no tactics or techniques are named.

Left blank: the **adversary**. The victims, capability and infrastructure are all named; "no idea who is behind it" is the empty corner. Capability, infrastructure and victim fail.

The nine: chosen by what each did, so it's **corrective**. Remedial passes, as plain English for the same training. Targeted fails: that's Kenji's team, chosen by role. Initial and ongoing fail too.

Report rate: 91 ÷ 260 × 100 = **35**.

- 0.35 fails: the fraction, not the percentage.
- 42.5 (or 43) fails: 91 ÷ 214, those who opened it as the base.
- 65 fails: the share who didn't report.
- 10 fails: that's the click rate, 26 ÷ 260.
- 3.5 fails: the share who entered a password, 9 ÷ 260.

Against August's 20%, reporting has recovered, and the first report came in 5 minutes.

Rosa's task: Hollin's schedule against what Larkspur has, ending in a list of what's missing: a **gap analysis**. Benchmarking fails: that's Hugo's February comparison with other firms. Self-assessment and compliance audit fail too.

Stretch: one control (the firewall rule) checked against what it's set to do: a **functional** test. Behavioural fails: no one's habits are being measured.

It draws on: **Gathering audit evidence**, **Audit scope and engagement types**, **Pen test environments**, **Reconnaissance**, **Functional and behavioural tests**, **An awareness programme** and **Measuring awareness**.
