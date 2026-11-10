+++
key = "investigation-sources"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Ben's badge opened the comms room door at the Geelong depot at 01:04 on Sunday. Ben says he was asleep at home, with the badge in his work bag in the depot's locker room.

Which source can show who really went through that door?"""
hint = "three of these record the badge, and the badge is what's in question. Which one records the person?"

[[check.items.options]]
text = "the badge reader's log for that door"
why = "The badge log already says Ben's badge opened it. It can't say who was holding the badge."

[[check.items.options]]
text = "the door controller's metadata for that event"
why = "Metadata about the event (which reader, which badge, the exact time) describes the badge, not who carried it."

[[check.items.options]]
text = "the footage from the camera over that door"
correct = true
why = "Surveillance footage shows the person at the door, so it confirms or rules out Ben whatever badge was used."

[[check.items.options]]
text = "the sign-ins on the comms room's console screens"
why = "Console sign-ins show what someone did inside, if they signed in at all, with an account that could be stolen too."

[[check.items]]
label = "Item 2"
question = """Tom needs to know when, and how many bytes, went from Brisbane's `10.20.40.0/24` to `203.0.113.226` on port 22 last Tuesday. The depot keeps a rolling 24-hour packet capture, flow records for 90 days, the web proxy's logs, and sign-in logs.

Which should he read?"""
hint = "check each one's reach: how far back it goes, and which traffic passes through it."

[[check.items.options]]
text = "the rolling packet capture"
why = "A capture would hold the bytes and more, but it keeps only the last 24 hours. Last Tuesday is long gone."

[[check.items.options]]
text = "the flow records"
correct = true
why = "Flow records keep who talked to whom, when, on which port and how many bytes, with no content, so they're light enough to keep 90 days."

[[check.items.options]]
text = "the proxy log"
why = "The web proxy carries web traffic. A connection on port 22 doesn't pass through it."

[[check.items.options]]
text = "the authentication log"
why = "Sign-in logs record who signed in, not how many bytes went where."

[[check.items]]
label = "Item 3"
question = """On Monday a supplier's bank details were changed in the finance system, after an email that looked like the supplier's. On Tuesday $38,000 went to the new account. Tom has the email and the system's audit log.

Who should he bring in first?"""
hint = "which team deals with the bank every day, and can act on the payment this morning?"

[[check.items.options]]
text = "HR, because a staff member acted on a fake email"
why = "HR may matter later if a policy was broken. Right now nobody in HR can do anything about the money."

[[check.items.options]]
text = "legal counsel, as a crime has clearly been committed"
why = "Legal will be needed, but the first call is to whoever can reach the bank before the money moves on."

[[check.items.options]]
text = "the cyber insurer, which may cover the whole loss"
why = "The insurer needs telling, but a claim doesn't stop a payment. Recovering the money first shrinks any claim."

[[check.items.options]]
text = "accounts, who deal with the bank every working day"
correct = true
why = "Accounts can ask the bank to recall the payment or freeze the receiving account, and the sooner they ask, the better the chance."
+++
# Investigation sources

## Concept

Logs and traces come in many types: **access** (logical sign-ins, and **physical** ones, such as badge readers), device, server, application, **authentication**, communication (mail, chat), **audit** (who changed what), endpoint and network. **Metadata** is data about data: a file's timestamps, an email's headers, a badge event's reader and time.

Other sources:

- **NetFlow/IPFIX**: who talked to whom, when, on which port, how many bytes; no content, so kept for months.
- **Packet captures**: the content itself, but heavy, so kept briefly.
- **Surveillance footage**: who was really there.
- **Security tools**' own alerts and logs, scans, automated reports and dashboards.

Each **stakeholder** brings what others can't: **HR** for staff conduct, **legal** for the law and evidence, **accounts** for money and the bank.

## Example

A gym's safe is found open. The keypad log shows the manager's code at 22:10; the camera shows a cleaner using it. HR handles the cleaner, and accounts tells the bank to stop the night's cheques.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Who used Ben's badge at 01:04 |
| 2 | Bytes to an outside address on port 22, last Tuesday |
| 3 | The first person to bring in after a fake payment |

Item 1: the camera footage is the only right pick. The door controller's metadata is the tempting trap, but like the badge log it describes the badge, not who held it. Console sign-ins show only what was done inside.

Item 2: the flow records are the only right pick. The packet capture is the tempting trap: it would hold everything, but only for 24 hours. Port 22 doesn't pass the web proxy, and sign-in logs don't count bytes.

Item 3: accounts is the only right pick. Legal counsel is the tempting trap: needed, but not first. HR and the insurer can't stop a payment.
