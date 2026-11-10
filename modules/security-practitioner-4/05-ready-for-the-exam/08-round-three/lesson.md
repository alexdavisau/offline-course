+++
key = "round-three"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A credit union writes down exactly what its team does each time a member forwards a suspected phishing email: who checks it, how copies are pulled from every mailbox, and who is told.

What kind of document is it?"""
hint = "it's for one kind of security incident, not a system's routine faults (see Governance and risk)."

[[check.items.options]]
text = "a runbook, for one system's routine faults"
why = "A runbook handles a system's faults, such as a jammed queue; this is a security incident."

[[check.items.options]]
text = "an incident response policy, approved by the board"
why = "A policy sets what must happen and who's responsible, not the steps for one kind of incident."

[[check.items.options]]
text = "a guideline, advice the team may adapt"
why = "A guideline is advice; these are steps the team must follow."

[[check.items.options]]
text = "a playbook, for one kind of security incident"
correct = true
why = "Set steps for one kind of security incident make a playbook; runbooks are for a system's operational faults. Taught in Guidelines, standards, procedures and plans (Governance and risk)."

[[check.items]]
label = "Item 2"
question = """A vet hospital loses about $10,000 a year to fake supplier invoices: that's its ALE. A payment check costing $6,000 a year would cut that ALE to $2,000.

What is the check worth, and should it go ahead?"""
hint = "start from the drop in the ALE, then take off what the check costs (see Governance and risk)."

[[check.items.options]]
text = "worth it: it saves $8,000 a year"
why = "That's the drop in losses, before the check's own $6,000 a year."

[[check.items.options]]
text = "worth it: it adds $2,000 a year"
correct = true
why = "Value = ALE before − ALE after − yearly cost = 10,000 − 2,000 − 6,000 = 2,000 a year, so it's worth doing. Taught in What a control is worth (Governance and risk)."

[[check.items.options]]
text = "worth it: it saves $4,000 a year"
why = "That takes the cost off the old ALE and forgets the $2,000 still lost."

[[check.items.options]]
text = "not worth it: it loses $4,000 a year"
why = "That treats the $2,000 left as the saving; the saving is the $8,000 drop."

[[check.items]]
label = "Item 3"
question = """A software start-up will show a larger firm its source code and customer list while the two discuss a partnership. Nothing is agreed yet, and the start-up wants the firm legally bound to keep what it sees to itself.

Which agreement fits FIRST?"""
hint = "nothing is agreed yet except the talks. Which one binds before anything is shown? (See Third parties and compliance.)"

[[check.items.options]]
text = "an MOU, setting out each side's intent"
why = "An MOU records intentions and usually doesn't bind; the start-up wants a binding promise."

[[check.items.options]]
text = "an MSA, setting terms for any future work"
why = "An MSA sets terms for work the firms will do together; none is agreed yet."

[[check.items.options]]
text = "an NDA, signed before anything is shared"
correct = true
why = "An NDA binds the other side to keep what it learns confidential, signed before the code is shown. Taught in Agreement types (Third parties and compliance)."

[[check.items.options]]
text = "a SOW, describing the partnership's first job"
why = "A SOW describes one job under existing terms; there's no job yet."

[[check.items]]
label = "Item 4"
question = """An insurer hires a firm to see whether its testers can get past reception, the badge doors and the night guard to reach the server room. The insurer briefs them fully first: floor plans, door and alarm layouts, and the guards' rota.

Which test is it?"""
hint = "two questions: what are they testing, and what do they start with? (See Audits, testing and awareness.)"

[[check.items.options]]
text = "a physical penetration test, in a known environment"
correct = true
why = "Getting past doors, badges and guards is physical testing, and a full briefing from the client makes it a known environment. Taught in Pen test environments (Audits, testing and awareness)."

[[check.items.options]]
text = "a physical penetration test, in an unknown environment"
why = "The insurer briefed them fully, so they start with every inside detail."

[[check.items.options]]
text = "a behavioural test of the reception staff"
why = "A behavioural test watches what staff really do; this one tries to get in."

[[check.items.options]]
text = "an integrated test with the security guards"
why = "Integrated testing has attack and defence working in step; the guards aren't in on it."

[[check.items]]
label = "Item 5"
question = """A shire council's managers spend a morning talking through an imagined ransomware outbreak around a table, with no systems touched, to check that everyone knows their role.

Which activity is it, and in which phase?"""
hint = "has anything happened yet? (See Incidents and investigations.)"

[[check.items.options]]
text = "a simulation, as part of identification"
why = "A simulation plays the scenario out on systems or a copy; and identification is spotting a real incident."

[[check.items.options]]
text = "lessons learned, after an incident is closed"
why = "Lessons learned follow a real incident; nothing has happened."

[[check.items.options]]
text = "a tabletop exercise, as part of recovery"
why = "Recovery brings systems back after an incident; this comes before any."

[[check.items.options]]
text = "a tabletop exercise, as part of preparation"
correct = true
why = "Talking an imagined incident through, touching no systems, is a tabletop exercise, and testing the plan before anything happens is preparation. Taught in Resilience testing (Resilience and recovery) and Incident response, phase by phase (Incidents and investigations)."

[[check.items]]
label = "Item 6"
question = """A clinic's change request: restart the directory server at 1 pm to apply an update, "a five-minute job". The change board notes that the booking system, the VPN and the voicemail all check passwords against that server.

Which two should the board require BEFORE approving?"""
hint = "a five-minute restart of one server: what else stops, and when would that hurt least? (See Controls and change.)"

[[check.items.options]]
text = "an emergency change, to get it done the same day"
why = "Nothing is broken, so it isn't an emergency, which would skip the review it needs."

[[check.items.options]]
text = "an impact analysis of everything relying on it"
correct = true
why = "Three services rely on the server, so a 'five-minute' restart stops them all; impact analysis finds the dependencies. Taught in Impact analysis (Controls and change)."

[[check.items.options]]
text = "a maintenance window outside clinic hours"
correct = true
why = "Done while the clinic is closed, the restart stops nothing anyone is using. Taught in Back out or fail forward (Controls and change)."

[[check.items.options]]
text = "a note in the change log once it has been done"
why = "Recording it is required, but afterwards, and it doesn't stop the outage."

[[check.items]]
label = "Item 7"
question = """A gym's sign-in page answers "no member with that email" for an unknown address and "wrong password" for a known one. Overnight its log shows 9,000 attempts from one address, each a different email, all with the password `x`.

What is the attacker MOST likely doing?"""
hint = "`x` won't open anything. So what is each attempt for? (See Reading the signs.)"

[[check.items.options]]
text = "user enumeration: learning which emails are members"
correct = true
why = "A throwaway password and a new email each time, against a page that answers differently for unknown members, finds which accounts exist. Taught in Credential attacks (Reading the signs)."

[[check.items.options]]
text = "password spraying: one common password, many members"
why = "Spraying tries a likely password; `x` is there only to draw the reply."

[[check.items.options]]
text = "brute force against a single member's account"
why = "Every attempt is a different account."

[[check.items.options]]
text = "credential stuffing with a list leaked elsewhere"
why = "Stuffing tries each leaked email with its own leaked password, not one throwaway."

[[check.items]]
label = "Item 8"
question = """Researchers at a teaching hospital set up a free online database, under one researcher's personal account, to share study data that includes patients' test results. IT finds out when a patient's name turns up in a search engine.

Which weakness does this BEST show?"""
hint = "the question is about the hospital's side: what did IT know? (See Weaknesses and attack surfaces.)"

[[check.items.options]]
text = "a supply chain attack carried out through that service"
why = "Nothing says the service was attacked; the weakness is that IT never knew the data went there."

[[check.items.options]]
text = "an unpatched system that IT failed to update"
why = "IT never ran it, so had nothing to patch."

[[check.items.options]]
text = "shadow IT, a service used without IT's knowledge"
correct = true
why = "A service used outside IT's approval and records is shadow IT: nobody checked it, and nobody knew the data was there. Taught in Old, unmanaged and unapproved (Weaknesses and attack surfaces)."

[[check.items.options]]
text = "a zero-day in the database service's code"
why = "Nothing points to a flaw in the service; the data was put somewhere nobody was watching."

[[check.items]]
label = "Item 9"
question = """A hotel's booking server keeps card numbers encrypted on its disk, and sends them to the bank over TLS. Attackers install malware that copies each card number out of the running booking software while a payment is processed.

Which state of the data did the hotel's controls leave unprotected?"""
hint = "where was each card number at the moment it was copied? (See Protecting data.)"

[[check.items.options]]
text = "at rest, as the disk encryption has failed"
why = "The disk encryption held; the numbers were copied from the running software, not the disk."

[[check.items.options]]
text = "in use, decrypted while being worked on"
correct = true
why = "While software works on data it holds it decrypted in memory: the data is in use, and disk encryption and TLS don't cover that state. Taught in Data types and states (Protecting data)."

[[check.items.options]]
text = "in transit, as TLS doesn't protect card payments"
why = "TLS protects the numbers on their way to the bank; they were taken before they were sent."

[[check.items.options]]
text = "structured, as card numbers have fixed fields"
why = "Structured is a type of data, not a state; the question asks where the data was."

[[check.items]]
label = "Item 10"
question = """A credit union already publishes SPF, DKIM and a DMARC policy of `p=reject`. It now wants members' mail apps to show its verified logo beside its emails, so fakes stand out.

What does it add?"""
hint = "which record exists only to show a brand in the inbox? (See Protecting apps and email.)"

[[check.items.options]]
text = "a second DKIM key, used to sign the logo's image"
why = "DKIM signs messages; a logo needs no key of its own."

[[check.items.options]]
text = "an SPF entry naming the servers that host the logo"
why = "SPF lists the servers that may send mail; it says nothing about logos."

[[check.items.options]]
text = "a DMARC change from reject to quarantine"
why = "Moving to quarantine wouldn't add a logo; DMARC is already enforced, and BIMI is what shows one."

[[check.items.options]]
text = "a BIMI record, which names where its logo is"
correct = true
why = "BIMI shows a brand's logo in the inbox, and only for a domain whose DMARC is enforced, as this one is. Taught in Email authentication (Protecting apps and email)."
+++
# Practice round three

## Concept

Ten practice items in the exam's style: four on **Security Program Management and Oversight** (domain 5.0), then six mixed, from across the other four domains, as the real exam mixes them.

Written fresh for this course, they aren't real exam questions, and this isn't a timed mock exam. Each option's line names the lesson that taught it.

In a mixed set, the first job is working out which area a question is from: a document type, a sum, an attack, a control. Once you know the area, the options sort themselves.

## Example

A library's finance officer asks what a year of laptop thefts costs, if each costs $2,000 and three happen a year. Which area is it?

A loss once, times a rate a year: that's the **ALE** sum, $6,000 a year.

## Try it

Pick an answer for each item; item 6 has two right options. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your picks.

## Hint

Before reading the options, name the area the question is from.

## Check

Practice in the exam's style, not a mock exam. Ten items, checked on their own; the right options are marked in the front matter, each with a line on why. The objective and home lesson each item tests:

| Item | Objective | Taught in |
|---|---|---|
| 1 | 5.1 | Guidelines, standards, procedures and plans (Governance and risk) |
| 2 | 5.2 | What a control is worth (Governance and risk) |
| 3 | 5.3 | Agreement types (Third parties and compliance) |
| 4 | 5.5 | Pen test environments (Audits, testing and awareness) |
| 5 | 4.7 | Resilience testing (Resilience and recovery) |
| 6 | 1.2 | Impact analysis (Controls and change) |
| 7 | 2.5 | Credential attacks (Reading the signs) |
| 8 | 2.4 | Old, unmanaged and unapproved (Weaknesses and attack surfaces) |
| 9 | 3.3 | Data types and states (Protecting data) |
| 10 | 4.1 | Email authentication (Protecting apps and email) |
