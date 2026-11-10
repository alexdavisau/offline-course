+++
key = "governance-documents"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Booking's message queue jams about once a month, always at night. Sam writes down what to do about it: check the queue's depth, restart the consumer service, replay the failed messages, and page Ana if it jams again within the hour. The first two steps are already a script.

What has Sam written?"""
hint = "it isn't for a kind of security incident, and it isn't a weekly chore. What is it tied to?"

[[check.items.options]]
text = "an SOP, so every engineer handles it alike"
why = "An SOP makes a routine task come out the same whoever does it. Sam's steps answer one system's fault, which makes them a runbook."

[[check.items.options]]
text = "a playbook for the monthly booking outage"
why = "A playbook is for a kind of security incident, with its decisions and roles. A jammed queue is an operations fault on one system."

[[check.items.options]]
text = "a runbook for that one system's fault"
correct = true
why = "Steps for one system's task or fault, partly scripted already: a runbook."

[[check.items.options]]
text = "a guideline the engineer may adapt"
why = "Sam's steps are meant to be followed, in order. A guideline is advice."

[[check.items]]
label = "Item 2"
question = """Every Monday a clerk at each depot counts the weekend's returned scanners against the dispatch list and files the result. Hollin's auditor found that the five depots count in five different ways, so their figures can't be compared. Hugo wants every depot doing it one way.

What should Hugo write?"""
hint = "the count is a routine task done by many different clerks. Which document makes it come out the same?"

[[check.items.options]]
text = "a standard operating procedure (SOP)"
correct = true
why = "A routine task, done every week by different people who must get comparable results: an SOP."

[[check.items.options]]
text = "a runbook for the scanner returns system"
why = "A runbook is the steps for one system's task or fault. This is a clerical routine across five depots, and no system has gone wrong."

[[check.items.options]]
text = "a standard for what the count must record"
why = "A standard could say what the count must include, but the clerks still need the steps that make five depots do it alike."

[[check.items.options]]
text = "a guideline for the five depots"
why = "Advice the depots may ignore is what they have now, in effect. The auditor needs the same method everywhere."

[[check.items]]
label = "Item 3"
question = """Sam is setting up a new booking database with the cloud provider. He has the provider's guide to setting its databases up securely, and RFC 8446, which defines TLS 1.3. Tom wants every Larkspur database to accept TLS 1.3 only, checked each quarter.

Where does Tom's requirement belong?"""
hint = "two of these explain how. Which one can make something mandatory at Larkspur?"

[[check.items.options]]
text = "in RFC 8446, the internet's TLS 1.3 standard"
why = "The RFC is a standard for how TLS 1.3 works. It can't require anything of Larkspur's databases."

[[check.items.options]]
text = "in the provider's implementation guide"
why = "The guide is advice on switching TLS 1.3 on. It isn't Larkspur's to make mandatory."

[[check.items.options]]
text = "in a reference architecture for databases"
why = "A reference architecture is a proven design to model on, not a requirement to be checked."

[[check.items.options]]
text = "in an encryption standard of Larkspur's"
correct = true
why = "A measurable must for every database, checked each quarter: Larkspur's encryption standard. The RFC and the guide help Sam meet it."
+++
# Guidelines, standards, procedures and plans

## Concept

**Policies, standards, procedures and guidelines**, in Security basics, gave four kinds of document. The exam names what goes in each:

- **Guidelines** advise: **benchmarks** (**Hardening to a benchmark**), **advisories** (a vendor's or an agency's warning), **implementation guides** (how to set a product up securely) and **reference architecture** (a proven design to model yours on).
- **Standards** are measurable musts: **baselines**, and rules for passwords, physical security and encryption. **RFCs** (requests for comments) publish the internet's standards, such as how TLS works.
- **Procedures** are steps. An **SOP** (standard operating procedure) makes a routine task come out the same whoever does it; a **runbook** is the steps for one system's task or fault, often partly scripted. A **playbook** is for a kind of security incident.
- **Plans**: business continuity and disaster recovery (**Business continuity and disaster recovery**).

Adopting a benchmark as your baseline turns advice into a standard.

## Example

A library's IT officer takes the published benchmark for its catalogue PCs, leaves out two checks the self-checkout software can't pass, and issues the rest as "Catalogue PC baseline: every PC must pass."

The benchmark was a **guideline**: advice anyone may use. The baseline is a **standard**: the library's own measurable must.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Steps for a fault on one system |
| 2 | One way for a routine task at five depots |
| 3 | Where a mandatory setting belongs |

Item 1: a runbook is the only right pick. An SOP is the tempting trap, but an SOP is for a routine task; Sam's steps answer one system's fault. A playbook is for a kind of security incident, and a guideline is advice.

Item 2: an SOP is the only right pick. A standard is the tempting trap: it can say what the count must record, but not how each clerk does it. A runbook is tied to one system's task or fault; a guideline is advice.

Item 3: Larkspur's own encryption standard is the only right pick. The RFC is the tempting trap: it is a standard, but for how TLS 1.3 works, not for what Larkspur requires. The implementation guide is the provider's advice, and a reference architecture is a design to model on.
