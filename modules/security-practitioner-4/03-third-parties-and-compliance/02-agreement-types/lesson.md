+++
key = "agreement-types"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hugo has told the depots that his help desk will answer 90% of their calls within two minutes. He checks the figure each month and reports it to Margaret. When it slipped to 82% in October, nobody paid or got anything back.

What is Hugo's 90%?"""
hint = "is anything owed when the figure slips? And who would owe it to whom, inside one company?"

[[check.items.options]]
text = "an SLA, as it's measured and reported monthly"
why = "Measured and reported, yes, but nothing is owed when it slips. An SLA is contracted, with a remedy."

[[check.items.options]]
text = "an SLO: a target with no remedy if missed"
correct = true
why = "A target the help desk aims for and reports on, with nothing owed when it's missed: a service-level objective."

[[check.items.options]]
text = "an MOU between IT and the five depots"
why = "An MOU records two parties' shared intent. Hugo's 90% is a measured target his team sets itself."

[[check.items.options]]
text = "an MSA covering the help desk's work for depots"
why = "An MSA is a supplier's master terms. There's no supplier here, only Larkspur's own help desk."

[[check.items]]
label = "Item 2"
question = """Larkspur and the Geelong council will use the depot's car park as a flood evacuation point. They sign two pages: Larkspur keeps the gate unlocked on flood warnings and the lights on; the council puts up signs, sends a warden and checks the plan each June. Neither pays the other.

What have they signed?"""
hint = "no money changes hands. Do the pages only say they mean to work together, or who does what?"

[[check.items.options]]
text = "an MOU, as it records what both sides intend"
why = "An MOU states shared intent and is usually not binding. These pages give each side duties it commits to."

[[check.items.options]]
text = "an SLA, since the gate and lights are a service"
why = "An SLA is a measured service level with a remedy if it's missed. Nothing here is measured or paid for."

[[check.items.options]]
text = "an MSA, the master terms for working together"
why = "An MSA sets the terms a supplier works under, for work that's paid for. Neither side is buying anything."

[[check.items.options]]
text = "an MOA, as it sets out what each side must do"
correct = true
why = "An agreement that commits each party to set duties, without being a commercial contract: a memorandum of agreement."

[[check.items]]
label = "Item 3"
question = """Last year Larkspur signed a security firm's terms: liability, confidentiality, payment and how disputes are settled. For this year's phishing simulation it signs two more pages: the dates, which staff are included, the three reports the firm will deliver and the fee.

What are the two pages?"""
hint = "the first document covers every job with the firm. What covers just this one?"

[[check.items.options]]
text = "a statement of work under the existing terms"
correct = true
why = "One piece of work, its deliverables, dates and price, under terms already agreed: a SOW under the MSA."

[[check.items.options]]
text = "a new MSA, because it covers a different service"
why = "The MSA already covers work with the firm. Each job under it needs its own SOW, not new master terms."

[[check.items.options]]
text = "an NDA, as the list of 260 staff is confidential"
why = "The staff list is confidential, but the existing terms already cover that. These pages define the job."

[[check.items.options]]
text = "an SLA for the reports the firm will deliver"
why = "Reports by a date are deliverables. An SLA measures an ongoing service against a level, with a remedy."
+++
# Agreement types

## Concept

Agreements with a supplier come in layers, and the exam names each:

- **MSA** (master services agreement): terms for the whole relationship: liability, confidentiality, payment, disputes.
- **SOW** (statement of work): one piece of work under the MSA: what's delivered, by when, for how much.
- **SLA** (service-level agreement): a contracted, measured level of service, with a remedy, often a **service credit**, if it's missed.
- **SLO** (service-level objective): a target someone aims for. It can sit inside an SLA or stand alone as a team's own goal, and carries no remedy of its own.
- **NDA** (non-disclosure agreement): what each side must keep secret.
- **MOU** (memorandum of understanding): a statement of shared intent, usually not binding.
- **MOA** (memorandum of agreement): goes further and sets each side's duties, often between public bodies.

To tell an SLA from an SLO, ask whether anything is owed when it slips.

## Example

A dental practice's booking software supplier promises 99.5% availability a month, and refunds 5% of the fee in any month it falls short. Its support team also aims to answer every call within ten minutes, with no refund if it doesn't.

The 99.5% is an **SLA**; the ten minutes is an **SLO**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A help desk's own target |
| 2 | Two pages between Larkspur and a council |
| 3 | Two pages for one job under signed terms |

Item 1: an SLO is the only right pick. An SLA is the tempting trap: the figure is measured and reported, but nothing is owed when it slips. An MOU records shared intent, and an MSA is a supplier's master terms.

Item 2: an MOA is the only right pick. An MOU is the tempting trap, but the pages commit each side to set duties, which goes beyond shared intent. No service is measured (SLA), and nothing is bought (MSA).

Item 3: a SOW under the firm's terms is the only right pick. A new MSA is the tempting trap, but the master terms already cover every job with the firm. The NDA's work is already done by those terms, and the reports are deliverables, not a service level.
