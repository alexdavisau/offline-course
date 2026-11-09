+++
key = "vendor-constraints"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A rival payroll provider quotes 30% less a year than Larkspur's. But Larkspur's seven years of pay history sit in the current provider's own format, which it exports only as PDFs, and the rostering tool feeds hours in through that provider's own interface, which nothing else accepts.

Margaret asks why Larkspur can't simply switch. What's the real reason?"""
hint = "the saving is large. What would make it hard to collect, whatever the rival charged?"

[[check.items.options]]
text = "vendor lock-in: what it holds can't easily move"
correct = true
why = "Data only the current provider can read back, and an interface nothing else accepts, make leaving far costlier than staying: vendor lock-in."

[[check.items.options]]
text = "ROI: a 30% saving can't pay back the move"
why = "A 30% saving would pay back most moves. It's the history and the feed that make this one so costly."

[[check.items.options]]
text = "jurisdiction: the rival may keep pay data elsewhere"
why = "Nothing says where the rival keeps data. The block is in what the current provider holds."

[[check.items.options]]
text = "staffing: Kenji's team is too small to run a switch"
why = "A small team makes any move harder, but the cost here comes from the data format and the feed."

[[check.items]]
label = "Item 2"
question = """A small local firm has bid to repair the depots' handheld scanners, which hold the day's deliveries and customers' signatures. Its price is the lowest and its four technicians are well reviewed. It has no outside audit report, answers questionnaires with one page, and won't sign a clause letting Larkspur inspect it.

What is Rosa's concern?"""
hint = "price and people look fine. What can't Larkspur get from this firm, whichever way it asks?"

[[check.items.options]]
text = "staffing: four technicians can't cover five depots"
why = "Nothing says four is too few, and the reviews are good. The gap is in proof, not people."

[[check.items.options]]
text = "financial: the lowest bid may be cutting corners"
why = "A low price is a reason to look harder, but every way of looking harder is closed."

[[check.items.options]]
text = "environment: scanners are repaired off Larkspur's site"
why = "Where the work happens matters less here than whether anyone can show the firm handles the data well."

[[check.items.options]]
text = "assurance: no way to show its controls really work"
correct = true
why = "No attestation, no real answers, no audit right: every assurance mechanism is missing, for devices that hold customers' data."

[[check.items]]
label = "Item 3"
question = """Tom likes a managed detection service. It watches Larkspur's logs around the clock and passes on about 40 alerts a week for Larkspur to look into. It costs less than one hire. Larkspur's security work is done by you, with Sam helping part-time between platform jobs.

What should weigh most before signing?"""
hint = "the service hands work back. Who at Larkspur would do it?"

[[check.items.options]]
text = "vendor lock-in to the service's alert format"
why = "Alerts are easy to move between tools. Nothing here ties Larkspur to this service."

[[check.items.options]]
text = "staffing: whether anyone has time to handle them"
correct = true
why = "The service finds; Larkspur still has to act. One analyst and a part-time helper may not get through 40 alerts a week: a staffing limitation."

[[check.items.options]]
text = "ROI: whether it costs less than the hire it replaces"
why = "It already costs less than one hire. What it saves only counts if the alerts get handled."

[[check.items.options]]
text = "assurance: whether its controls have been audited"
why = "Worth checking, but the alerts themselves are what will overwhelm Larkspur first."
+++
# Limits on choosing a vendor

## Concept

Some limits on choosing or keeping a vendor aren't about its security at all. The exam lists them:

- **Vendor lock-in**: leaving would cost so much (rewrites, data formats, retraining) that switching isn't realistic.
- **Geography** and **jurisdiction**: where the vendor, its staff and your data are, and whose laws apply there.
- **Legal and regulatory factors**: laws or contracts that rule options in or out.
- **Staffing limitations** and **resource availability**: whether you have the people, time, money and equipment to run what you buy and act on it.
- **Environment**: the conditions it must work in, such as heat, dust, power or remote sites.
- **Financial** limits and **ROI** (return on investment): whether it pays back what it costs.
- **Assurance mechanisms**: what proof you can get that its controls work, such as audits, attestations and test results.

Several usually apply. Ask which one decides the case.

## Example

A community radio station wants to stream from a hilltop hut. The cheapest encoder needs a cooled room and steady mains power; the hut has neither.

Price and people aren't the problem: the **environment** is.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Why Larkspur can't switch payroll provider |
| 2 | A cheap repairer that offers no proof |
| 3 | A service that hands back work |

Item 1: vendor lock-in is the only right pick. ROI is the tempting trap, but a 30% saving would pay back most moves; what makes this one so costly is the PDF-only history and the one-provider feed. Jurisdiction and staffing aren't what the facts point to.

Item 2: assurance is the only right pick. A low bid is the tempting trap, but it is only a reason to look harder, and every way of looking is closed. Nothing suggests too few staff, and where the repairs happen matters less than whether anyone can vouch for them.

Item 3: staffing is the only right pick. ROI is the tempting trap: the service costs less than a hire, but it still hands Larkspur 40 alerts a week. The alerts are easy to move (no lock-in), and assurance won't help if nobody can handle them.
