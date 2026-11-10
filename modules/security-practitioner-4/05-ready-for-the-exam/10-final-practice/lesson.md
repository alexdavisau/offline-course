+++
key = "final-practice"
work_area = "answer"
project = true
builds_on = ["exam-format", "domains-and-weights", "scenario-questions", "pbq-firewall", "pbq-logs", "round-one", "round-two", "round-three", "after-you-pass"]

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Each quarter, a hospital's executive committee reviews the risk register and decides which risks get funding for new controls.

Which category of control is that review?"""
hint = "is it a system, a place, a daily task, or oversight? (See Controls and change.)"

[[check.items.options]]
text = "operational: a task people carry out routinely"
why = "Operational controls are tasks people do day to day, such as patrols or backups; this is oversight of them."

[[check.items.options]]
text = "technical: decisions about the hospital's systems"
why = "Technical controls are carried out by systems; a committee's decision isn't."

[[check.items.options]]
text = "managerial: oversight of risk and its treatment"
correct = true
why = "Reviewing risk and deciding how it's treated is a management activity: a managerial control. Taught in Four categories of control (Controls and change)."

[[check.items.options]]
text = "physical: protecting the hospital's sites"
why = "Nothing here protects a place."

[[check.items]]
label = "Item 2"
question = """A government tender portal requires every bid to be signed with the bidder's private key, and checks each signature with the bidder's public key.

Which two properties does this give the portal?"""
hint = "a signature is made with something only the bidder has, over the bid itself (see Keys and certificates)."

[[check.items.options]]
text = "integrity: any change to the bid is detected"
correct = true
why = "The signature covers the bid's hash, so any change breaks it. Taught in Signing with a private key (Keys and certificates)."

[[check.items.options]]
text = "confidentiality: nobody else can read the bid"
why = "Signing hides nothing: anyone with the public key can check it, and the bid itself is readable."

[[check.items.options]]
text = "availability: the portal always receives the bid in time"
why = "A signature says nothing about delivery."

[[check.items.options]]
text = "non-repudiation: the bidder can't deny sending it"
correct = true
why = "Only the bidder holds the private key, so a valid signature shows the bidder made it. Taught in Signing with a private key (Keys and certificates)."

[[check.items]]
label = "Item 3"
question = """A council's new rates system went live at 6 am, after a one-way data migration: the old system's data can't be put back. At 9 am staff find that one report prints dates in the wrong format. A one-line correction has already passed testing.

What should the team do?"""
hint = "what can't be undone, and what's ready to go? (See Controls and change.)"

[[check.items.options]]
text = "back out, restoring the old system from last night"
why = "Last night's old system lacks this morning's work, and the migration can't be undone."

[[check.items.options]]
text = "fail forward, applying the small tested fix"
correct = true
why = "The migration is one-way, so backing out isn't possible, and a small tested fix moves the change forward to where it should be. Taught in Back out or fail forward (Controls and change)."

[[check.items.options]]
text = "leave it until the next planned release"
why = "Staff are using the report now, and a tested fix is ready."

[[check.items.options]]
text = "stop all access until the vendor rewrites it"
why = "A wrong date format doesn't justify stopping all access."

[[check.items]]
label = "Item 4"
question = """Trying to help a colleague find a figure, a university's finance officer uploads the staff salary spreadsheet to a public file-sharing link and posts the link in a group chat that includes students.

Which threat actor does she represent?"""
hint = "is anything here meant to cause harm? (See Threats and where they come from.)"

[[check.items.options]]
text = "a malicious insider leaking for revenge"
why = "Nothing suggests revenge; she meant to help."

[[check.items.options]]
text = "a hacktivist exposing pay inequality"
why = "A hacktivist leaks for a cause, and she has none here."

[[check.items.options]]
text = "an unskilled attacker sharing what she found"
why = "Unskilled attackers break in from outside; she's staff using her own access."

[[check.items.options]]
text = "an accidental, unintentional insider"
correct = true
why = "She's inside, and the harm came from a mistake, not intent: an accidental insider. Taught in Threat actors in depth (Threats and where they come from)."

[[check.items]]
label = "Item 5"
question = """A dental clinic's installer sets up a recorder for its cameras, and opens its web login to the internet so the owner can watch from home. The login is still the maker's `admin` / `admin`. A week later, the recordings are posted online.

Which two vectors were used?"""
hint = "how did the attackers reach the recorder, and how did they get past its login? (See Weaknesses and attack surfaces.)"

[[check.items.options]]
text = "a supply chain attack through the installer's firm"
why = "The installer set it up badly, but nothing shows the installer's firm was compromised."

[[check.items.options]]
text = "default credentials, unchanged since the box"
correct = true
why = "The maker's login was never changed, so anyone could sign in. Taught in Identity and cloud surfaces (Weaknesses and attack surfaces)."

[[check.items.options]]
text = "an open service port reachable from anywhere"
correct = true
why = "Opening the login to the internet left a listening service anyone could reach. Taught in Ports and services (Weaknesses and attack surfaces)."

[[check.items.options]]
text = "an unsecured Bluetooth link from the recorder"
why = "Nothing used a radio link; the attackers came in over the internet."

[[check.items]]
label = "Item 6"
question = """At a hosting company, a flaw in the virtualisation software lets code running in one customer's virtual machine read memory belonging to the host and to other customers' machines. The maker published a fix last month.

Which weakness is it?"""
hint = "where does the flaw sit, and does its maker know of it? (See Weaknesses and attack surfaces.)"

[[check.items.options]]
text = "VM escape, out of one guest into the others"
correct = true
why = "Code in a virtual machine reaching the host and the other guests is VM escape. Taught in Device surfaces (Weaknesses and attack surfaces)."

[[check.items.options]]
text = "VM sprawl: forgotten, unpatched machines"
why = "Sprawl is about forgotten VMs; this flaw is in the software under every VM."

[[check.items.options]]
text = "a zero-day: a flaw with no fix from its maker"
why = "The maker knows and has published a fix, so it's an unpatched flaw, not a zero-day."

[[check.items.options]]
text = "an OS-based flaw inside the customer's own VM"
why = "The flaw is in the virtualisation layer, below each customer's own operating system."

[[check.items]]
label = "Item 7"
question = """Weeks after a contractor's last day, a factory's stock database is wiped at midnight on the first of the month. The investigator finds a scheduled job, added from the contractor's account before she left, that runs a wipe only if her account no longer exists.

What is the job?"""
hint = "what made it run when it did? (See Reading the signs.)"

[[check.items.options]]
text = "a rootkit, hiding her access from the admins"
why = "A rootkit hides malware deep in the system; this job sat in plain sight in the scheduler."

[[check.items.options]]
text = "a worm, copying itself on to the factory's other servers"
why = "Nothing spread; one job on one server waited for its moment."

[[check.items.options]]
text = "a logic bomb, waiting for a condition to come true"
correct = true
why = "Code that lies in wait and runs only when a condition is met, here her account being gone, is a logic bomb. Taught in Malware families (Reading the signs)."

[[check.items.options]]
text = "a trojan posing as a routine maintenance job"
why = "A trojan is installed by a user who thinks it's wanted; what defines this one is its trigger."

[[check.items]]
label = "Item 8"
question = """A lender's model, trained on twenty years of its own past loan decisions, turns down applicants from three suburbs far more often than others with the same income and debts. A review finds no tampering with the model or its data.

Which AI risk is this?"""
hint = "where did the model learn the pattern? (See AI threats.)"

[[check.items.options]]
text = "poisoning, from training data an attacker altered"
why = "Poisoning needs someone adding bad examples; the skew came from the lender's own history."

[[check.items.options]]
text = "bias, learnt from the skew in its history"
correct = true
why = "Unfair results for some groups, learnt from historic data, are bias. Taught in Hallucination, bias and explainability (AI threats)."

[[check.items.options]]
text = "hallucination, inventing confident answers"
why = "The model isn't inventing facts; it's repeating a pattern in its data."

[[check.items.options]]
text = "evasion, as applicants rework their forms"
why = "Evasion means inputs reworked to fool a model; these applicants did nothing unusual."

[[check.items]]
label = "Item 9"
question = """A research lab makes staff type a 30-character password at each shared instrument every 10 minutes. Within a month, passwords are taped to half the screens.

Which technical consideration did the design miss?"""
hint = "what are the taped-up passwords telling you? (See Architecture choices.)"

[[check.items.options]]
text = "availability: whether the instruments stay up"
why = "The instruments are up; the control is being dodged."

[[check.items.options]]
text = "compute: whether the instruments can run the check"
why = "The instruments run the check fine; the people are the problem."

[[check.items.options]]
text = "cost: what the longer passwords add each year"
why = "Nothing here is about money."

[[check.items.options]]
text = "usability: so painful that staff work round it"
correct = true
why = "Staff taping passwords up is the sign of a control too painful to use: usability. Taught in Technical considerations (Architecture choices)."

[[check.items]]
label = "Item 10"
question = """At a law firm, six IT staff each connect straight from their everyday laptops to the document server's admin console, from wherever they are. The partners want admin access kept to one controlled, recorded path.

Which fits BEST?"""
hint = "which device is built to be the one way into a sensitive zone? (See Securing the architecture.)"

[[check.items.options]]
text = "a jump server as the single, logged way in"
correct = true
why = "A hardened jump server, reached first and recording every session, gives one controlled path into a sensitive zone. Taught in Device placement (Securing the architecture)."

[[check.items.options]]
text = "a proxy for the staff's web traffic"
why = "A proxy inspects requests users send out; it isn't a path for admins in."

[[check.items.options]]
text = "an IDS sensor on the document server's switch"
why = "An IDS could spot odd sessions, but doesn't control the path."

[[check.items.options]]
text = "a load balancer in front of the document server"
why = "A load balancer spreads users' traffic across servers; it doesn't control admin access."

[[check.items]]
label = "Item 11"
question = """A furniture maker sends a factory overseas the drawings and measurements for a chair it hasn't released yet, under a confidentiality clause. The drawings name no person.

Which compliance category do they fall in?"""
hint = "what does the maker own here? (See Protecting data.)"

[[check.items.options]]
text = "personal information about its designers"
why = "The drawings name nobody."

[[check.items.options]]
text = "legal data, as a contract covers them"
why = "Legal data is contracts and court matters themselves; the drawings are what the clause protects."

[[check.items.options]]
text = "intellectual property, its own designs"
correct = true
why = "Designs, methods and code a business owns are intellectual property. Taught in Data life cycle and compliance (Protecting data)."

[[check.items.options]]
text = "financial data, as they set the chair's price"
why = "Financial data is cards and accounts; drawings aren't."

[[check.items]]
label = "Item 12"
question = """An accounting firm's backup software has reported "success" every night for two years. Nobody has ever restored anything from it.

What would MOST improve confidence that the firm could recover from losing its file server?"""
hint = "what does a 'success' message actually prove? (See Resilience and recovery.)"

[[check.items.options]]
text = "backups twice a night instead of once"
why = "More of an untested backup is still untested."

[[check.items.options]]
text = "keeping each night's backup for seven years"
why = "Keeping untested backups longer doesn't show they restore."

[[check.items.options]]
text = "a second copy of every backup on immutable storage off site"
why = "Immutability protects backups from deletion, not from never having worked."

[[check.items.options]]
text = "restoring the file server in a test, and timing it"
correct = true
why = "Only a restore shows the backups hold what's needed and how long it takes; 'success' only says the job ran. Taught in Incremental restore (Resilience and recovery)."

[[check.items]]
label = "Item 13"
question = """A high school wants to block one online game its students play in class. The game runs over HTTPS on port 443, like every website the school still needs.

Which control can block it BEST?"""
hint = "what does the game share with every site the school needs? (See Hardening and containment.)"

[[check.items.options]]
text = "a layer 4 firewall rule that denies port 443"
why = "Denying 443 would block every website the school needs."

[[check.items.options]]
text = "a layer 7 firewall rule that knows the application"
correct = true
why = "Port 443 carries the game and every needed site alike, so only a firewall reading the traffic itself can block one and pass the rest. Taught in Firewalls and filters (Hardening and containment)."

[[check.items.options]]
text = "a rate limit on how much web traffic each student may send"
why = "Slowing traffic slows everything, and the game may still run."

[[check.items.options]]
text = "a WAF in front of the school's own web server"
why = "A WAF protects the school's own web apps; it doesn't filter students' browsing."

[[check.items]]
label = "Item 14"
question = """A council's scan flags its mail gateway for accepting TLS 1.0. The gateway is fully up to date; its maker's guide says older versions can be switched off in its settings, and every partner already uses TLS 1.2 or later.

Which remediation fits BEST?"""
hint = "is anything missing that a patch could add? (See Assets and vulnerabilities.)"

[[check.items.options]]
text = "a configuration change retiring the old version"
correct = true
why = "The gateway is current, and the weakness is a setting: switching TLS 1.0 off is a configuration change. Taught in Remediate and verify (Assets and vulnerabilities)."

[[check.items.options]]
text = "a patch from the maker to remove TLS 1.0"
why = "It's already up to date; there's no patch for a setting."

[[check.items.options]]
text = "an exception, owned and reviewed each year"
why = "An exception accepts the risk when it can't be fixed, and this can be fixed today."

[[check.items.options]]
text = "a compensating rule blocking old TLS at the edge"
why = "A compensating control buys time when the fix isn't possible; the fix is one setting away."

[[check.items]]
label = "Item 15"
question = """A sports league's new mobile app will let members sign in with an account they already have at a large online identity provider. The app needs to know which member has signed in, and nothing else from that account.

Which BEST fits?"""
hint = "one of these, on its own, never says who the user is (see Identity and access)."

[[check.items.options]]
text = "OAuth alone, with an access token for the app"
why = "An access token lets the app do something, but on its own it doesn't say who the user is."

[[check.items.options]]
text = "SAML, with an XML assertion through the browser"
why = "SAML is the usual choice for organisations' web apps, not a mobile app signing in with a consumer account."

[[check.items.options]]
text = "OpenID Connect, its ID token naming the user"
correct = true
why = "OIDC adds an ID token naming the user on top of OAuth, and is common in mobile apps. Taught in Federation and single sign-on (Identity and access)."

[[check.items.options]]
text = "LDAP lookups against the provider's directory"
why = "LDAP queries an organisation's own directory; the provider doesn't open its directory to apps."

[[check.items]]
label = "Item 16"
question = """Two weeks after a phishing incident closed, a hospital asks two questions: what let the message reach staff, and what its responders should do differently.

Which two post-incident activities answer them?"""
hint = "one asks why it happened, the other how the team did (see Incidents and investigations)."

[[check.items.options]]
text = "eradication of whatever the attacker left behind"
why = "Eradication comes before the incident is closed."

[[check.items.options]]
text = "root cause analysis of how the email got through"
correct = true
why = "Asking why until reaching a cause that can be fixed is root cause analysis. Taught in Incident response, phase by phase (Incidents and investigations)."

[[check.items.options]]
text = "a tabletop exercise on a different, imagined attack"
why = "A tabletop prepares for future incidents; it doesn't examine this one."

[[check.items.options]]
text = "a lessons-learned review of the team's response"
correct = true
why = "Reviewing how the response went, and what to change, is lessons learned. Taught in Incident response, phase by phase (Incidents and investigations)."

[[check.items]]
label = "Item 17"
question = """An intruder used an old Telnet service on a factory's controller last night. The plant's network sensor kept both flow records and a full packet capture of that segment. The investigator needs the exact commands the intruder typed.

Which source shows them?"""
hint = "which source keeps what was inside the traffic? (See Incidents and investigations.)"

[[check.items.options]]
text = "the packet capture, which holds the traffic itself"
correct = true
why = "Telnet sends what's typed as clear text, and a packet capture keeps the packets' contents, so the commands are in it. Taught in Investigation sources (Incidents and investigations)."

[[check.items.options]]
text = "the flow records, which list each conversation and its size"
why = "Flow records give who talked to whom, when and how much, never the contents."

[[check.items.options]]
text = "the controller's metadata for each login"
why = "Metadata about a login says when and from where, not what was typed."

[[check.items.options]]
text = "the sensor's dashboard of alerts for the night"
why = "A dashboard shows alerts, not a session's contents."

[[check.items]]
label = "Item 18"
question = """A concert-ticket site is knocked offline by a flood of traffic about three times a year. Each outage costs about 25% of a day's sales, and a day's sales average $16,000.

What is the annualised loss expectancy?"""
hint = "one outage's loss first, then a year's (see Governance and risk)."

[[check.items.options]]
text = "$4,000 a year"
why = "That's one outage's loss, the SLE, before the three a year."

[[check.items.options]]
text = "$48,000 a year"
why = "That leaves out the exposure factor: each outage loses a quarter of a day's sales, not all of it."

[[check.items.options]]
text = "about $1,333 a year"
why = "That divides by the ARO; the yearly loss multiplies by it."

[[check.items.options]]
text = "$12,000 a year"
correct = true
why = "SLE = $16,000 × 25% = $4,000; ALE = SLE × ARO = $4,000 × 3 = $12,000. Taught in SLE, ARO and ALE and The exposure factor (Governance and risk)."

[[check.items]]
label = "Item 19"
question = """On their first morning, every new staff member at a shipping broker reads the anti-bribery policy and signs a form saying they have read and understood it.

What is the signed form?"""
hint = "what can a new starter truthfully vouch for on day one? (See Third parties and compliance.)"

[[check.items.options]]
text = "an attestation that the policy is being followed"
why = "An attestation states that controls or records are right; a new starter can only say they've read it."

[[check.items.options]]
text = "an internal compliance report on training"
why = "A compliance report goes to management or a regulator about the programme; this is one person's form."

[[check.items.options]]
text = "an acknowledgement of the rules they were given"
correct = true
why = "Signing to say you've read and understood a policy is an acknowledgement; an attestation vouches that something is true or working. Taught in A compliance programme (Third parties and compliance)."

[[check.items.options]]
text = "an NDA covering the broker's client lists"
why = "An NDA protects confidential information; this form is about a policy."

[[check.items]]
label = "Item 20"
question = """At a construction firm, a message from a project manager's real mailbox, which an attacker had taken over, asked accounts to change a subcontractor's bank details before Friday's payment run. Accounts paid $62,000 to the attacker.

Which awareness topic does this point to MOST?"""
hint = "where did it happen, and what was asked for? (See Audits, testing and awareness.)"

[[check.items.options]]
text = "removable media and cables found on site"
why = "No USB stick or cable was involved."

[[check.items.options]]
text = "business email compromise, checked by a call"
correct = true
why = "A real but taken-over mailbox asking to redirect a payment is business email compromise; training teaches checking such requests by phone on a known number. Taught in An awareness programme (Audits, testing and awareness)."

[[check.items.options]]
text = "password and credential management"
why = "The mailbox was taken somehow, but the loss came from paying on an email's word."

[[check.items.options]]
text = "remote and hybrid work, from home and site offices"
why = "Nothing here depends on where staff worked."

[[check.items]]
label = "Stretch: item 21"
question = """Two findings at a council, with their CVSS base scores and the start of each vector:

```
id   score  vector
R-4  8.2    AV:L/AC:L/PR:H/UI:N
R-9  7.5    AV:N/AC:L/PR:N/UI:N
```

Nothing else is known about either system. Which should be fixed FIRST?"""
hint = "read the vectors, not just the scores: who could use each flaw? (See Weaknesses and attack surfaces.)"
optional = true

[[check.items.options]]
text = "R-9: anyone on the network, no account needed"
correct = true
why = "R-9 works across the network with no account (AV:N, PR:N); R-4 needs an attacker already on the machine with high privileges (AV:L, PR:H). Taught in CVSS scores and Prioritising vulnerabilities (Weaknesses and attack surfaces)."

[[check.items.options]]
text = "R-4: its score is higher, so its risk is higher"
why = "A base score describes the flaw; R-4's vector shows only someone already holding admin on the machine can use it."

[[check.items.options]]
text = "R-4: local flaws are worse, as they're inside"
why = "Local means the attacker must already be on the machine, which is harder to reach, not worse."

[[check.items.options]]
text = "either: both are high, so the order doesn't matter"
why = "Both are in the high band, but the vectors show one is far easier to reach."
+++
# Project: final practice

## Concept

This is the chapter's project, and the last in the course. There's no new idea in it. Twenty practice items from all five domains, roughly in the exam's proportions: three from 1.0, five from 2.0, four from 3.0, five from 4.0 and three from 5.0. Then one harder stretch item that needs two chapters at once.

Like the rounds, they're written fresh for this course, in the exam's style. They aren't real exam questions, and this isn't a timed mock exam: take as long as you need, and use each option's line to find what to revisit.

## Example

One item, worked through:

A florist's card terminal is stolen from its counter. Which **FIRST**: buy a new terminal, or tell the bank to block it?

A new one can wait a day; the stolen one works until it's blocked. **Tell the bank**.

## Try it

Pick an answer for each item; items 2, 5 and 16 have two right options. The stretch item is optional, and the project passes without it. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your picks.

## Hint

Find the key word, name the area, strike out the plainly wrong, then choose using only the facts given.

## Check

Practice in the exam's style, not a mock exam. Twenty required items and one stretch, each checked on its own; the right options are marked in the front matter, each with a line on why. The objective and home lesson each item tests:

| Item | Objective | Taught in |
|---|---|---|
| 1 | 1.1 | Four categories of control (Controls and change) |
| 2 | 1.3 | Signing with a private key (Keys and certificates) |
| 3 | 1.2 | Back out or fail forward (Controls and change) |
| 4 | 2.2 | Threat actors in depth (Threats and where they come from) |
| 5 | 2.3 | Identity and cloud surfaces and Ports and services (Weaknesses and attack surfaces) |
| 6 | 2.4 | Device surfaces (Weaknesses and attack surfaces) |
| 7 | 2.5 | Malware families (Reading the signs) |
| 8 | 2.6 | Hallucination, bias and explainability (AI threats) |
| 9 | 3.1 | Technical considerations (Architecture choices) |
| 10 | 3.2 | Device placement (Securing the architecture) |
| 11 | 3.3 | Data life cycle and compliance (Protecting data) |
| 12 | 3.4 | Incremental restore (Resilience and recovery) |
| 13 | 4.1 | Firewalls and filters (Hardening and containment) |
| 14 | 4.3 | Remediate and verify (Assets and vulnerabilities) |
| 15 | 4.5 | Federation and single sign-on (Identity and access) |
| 16 | 4.7 | Incident response, phase by phase (Incidents and investigations) |
| 17 | 4.8 | Investigation sources (Incidents and investigations) |
| 18 | 5.2 | SLE, ARO and ALE and The exposure factor (Governance and risk) |
| 19 | 5.4 | A compliance programme (Third parties and compliance) |
| 20 | 5.6 | An awareness programme (Audits, testing and awareness) |
| 21 | 2.1 + 4.3 | CVSS scores and Prioritising vulnerabilities (Weaknesses and attack surfaces) |
