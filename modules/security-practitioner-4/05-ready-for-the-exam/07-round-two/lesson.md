+++
key = "round-two"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A charity's donation form runs as serverless functions at a cloud provider. A trustee says the provider now handles all of the form's security.

Which two parts are still the charity's?"""
hint = "what does the charity write and set up itself? (See Architecture choices.)"

[[check.items.options]]
text = "patching the operating system under each function"
why = "With serverless there's no server for the customer to patch: the provider runs it."

[[check.items.options]]
text = "physical security at the provider's data centres"
why = "The provider secures its own buildings, for every customer."

[[check.items.options]]
text = "each function's permissions to other services"
correct = true
why = "Every function has its own permissions, and setting them is the customer's job. Taught in Cloud architecture (Architecture choices)."

[[check.items.options]]
text = "where its functions' secrets are kept"
correct = true
why = "Keys and passwords the functions use are the charity's to store safely and rotate. Taught in Cloud architecture (Architecture choices)."

[[check.items]]
label = "Item 2"
question = """An access review at a winery finds that an IT officer, who moved from accounts to the cellar systems team and then to sales, still holds the rights of all three jobs.

What does the review show, and what's the fix?"""
hint = "she's still the same person, in one job now. What's wrong is what she's kept (see Securing the architecture)."

[[check.items.options]]
text = "privilege creep: remove rights her job doesn't use"
correct = true
why = "Rights collected job after job and never removed are privilege creep; the fix is to strip what her current role doesn't need. Taught in Service account management (Securing the architecture)."

[[check.items.options]]
text = "a gMSA problem: give her a managed account"
why = "A gMSA is a service account whose password the directory rotates; it's not for a person."

[[check.items.options]]
text = "role-based access: add her to a combined role"
why = "A role made of all three jobs would make the creep official."

[[check.items.options]]
text = "an orphaned account: disable it and issue a new one"
why = "An orphaned account has no owner; hers has one, who still works there."

[[check.items]]
label = "Item 3"
question = """A pharmacy chain's loyalty system must recognise a customer's 9-digit health card number at every visit, but never needs to read the number again. An analyst proposes storing a plain SHA-256 hash of each number instead.

What's the weakness in the plan?"""
hint = "how many different 9-digit numbers are there to try? (See Protecting data.)"

[[check.items.options]]
text = "SHA-256 collisions would merge two customers' visits"
why = "Nobody has found a SHA-256 collision; that isn't the weakness."

[[check.items.options]]
text = "all billion numbers can be hashed to find matches"
correct = true
why = "A hash always gives the same output for the same input, so with only a billion possible numbers, an attacker hashes them all and matches a stolen list. Taught in Tokenisation and de-identification (Protecting data)."

[[check.items.options]]
text = "a hash can be decrypted by anyone with the key"
why = "A hash has no key and isn't decrypted; it's guessed."

[[check.items.options]]
text = "the hash changes each visit, so matching fails"
why = "The same number always gives the same hash, which is why matching works, and why guessing works too."

[[check.items]]
label = "Item 4"
question = """Ransomware at a dental group encrypted its servers. The attackers then deleted every backup, using an administrator account they had stolen.

Which property of the backups would have saved them?"""
hint = "the attackers had an administrator's rights. What could stand even against those? (See Resilience and recovery.)"

[[check.items.options]]
text = "replication of each backup to a second site"
why = "Replication copies each change, so the deletions would have been copied too."

[[check.items.options]]
text = "snapshots taken every hour on the same storage"
why = "Snapshots on the same storage go with it, and the stolen account could delete them."

[[check.items.options]]
text = "backups encrypted with a key only IT holds"
why = "Encryption stops others reading the backups; it doesn't stop them being deleted."

[[check.items.options]]
text = "immutable copies no account can delete early"
correct = true
why = "Immutable backups can't be changed or deleted before their set date, even by an administrator, so stolen admin rights can't remove them. Taught in Incremental restore (Resilience and recovery)."

[[check.items]]
label = "Item 5"
question = """A ski resort needs a new switch for its lift controls. Its business impact analysis says the lifts may be stopped for at most one hour.

- Model K: MTBF 60,000 hours. A failed unit means a two-day wait for a technician.
- Model R: MTBF 20,000 hours. The resort keeps a spare, and staff swap it in 15 minutes.

Which fits BEST?"""
hint = "the limit is on how long a stop lasts, not how often stops happen (see Resilience and recovery)."

[[check.items.options]]
text = "K: failing a third as often outweighs repair time"
why = "Fewer failures help, but each K failure stops the lifts for two days, far past the hour."

[[check.items.options]]
text = "K: with that MTBF it will never fail in service"
why = "MTBF is an average; any unit can fail tomorrow."

[[check.items.options]]
text = "R: its short MTTR keeps any stop under the hour"
correct = true
why = "The one-hour limit is about how long a failure lasts: R's 15-minute swap fits it every time, while any K failure means two days. Taught in MTBF and MTTR (Resilience and recovery)."

[[check.items.options]]
text = "R: its lower MTBF means it fails less often"
why = "A lower MTBF means failing more often; R wins on repair time."

[[check.items]]
label = "Item 6"
question = """A home-care agency's nurses carry agency phones holding patients' notes. Last month one nurse installed a fake app that copied notes. The agency wants every phone to need a screen lock, to run only approved apps, and to be wiped remotely if it's lost.

Which control fits BEST?"""
hint = "which control sets rules on the phones themselves, wherever they are? (See Hardening and containment.)"

[[check.items.options]]
text = "mobile device management for every phone"
correct = true
why = "Setting a lock, limiting apps and wiping a lost device, across every phone, is what MDM does. Taught in Endpoints and network access (Hardening and containment)."

[[check.items.options]]
text = "endpoint detection and response on each handset"
why = "EDR watches for and responds to attacks on a device; it doesn't set locks, limit apps or wipe lost phones."

[[check.items.options]]
text = "network access control on the office Wi-Fi"
why = "NAC checks devices joining a network; the nurses' phones are out on visits."

[[check.items.options]]
text = "DLP rules on the agency's outgoing email"
why = "Email DLP checks messages leaving; notes on a lost phone never pass through it."

[[check.items]]
label = "Item 7"
question = """A school is decommissioning its old mail server. Its records schedule says staff mail must be kept for seven years.

Which two steps must happen before the server leaves the building?"""
hint = "keeping the mail doesn't need the old server (see Assets and vulnerabilities)."

[[check.items.options]]
text = "keep the server running, unused, for the seven years"
why = "That keeps the mail, but leaves an old, unpatched server running for years with nobody using it."

[[check.items.options]]
text = "copy the mail the schedule keeps to an archive"
correct = true
why = "Data retention comes first at decommissioning: what the schedule keeps moves somewhere it stays findable. Taught in Legal holds and retention (Third parties and compliance)."

[[check.items.options]]
text = "send it to the recycler as it is, to be reused"
why = "Sent as it is, seven years of mail leaves with it."

[[check.items.options]]
text = "sanitise its drives and keep the certificate"
correct = true
why = "Then the drives are sanitised or destroyed, with a certificate as proof. Taught in Running the asset life cycle (Assets and vulnerabilities)."

[[check.items]]
label = "Item 8"
question = """An online retailer wants people outside the company searching its public shop for weaknesses all year round, with a reward only when a report proves real and new.

What should it set up?"""
hint = "which option invites outsiders in, and pays them? (See Assets and vulnerabilities.)"

[[check.items.options]]
text = "a responsible disclosure policy and a contact"
why = "A disclosure policy tells finders how to report safely, but offers no reward and invites nobody to search."

[[check.items.options]]
text = "a penetration test each year by one hired firm"
why = "A pen test is one firm for an agreed period, paid whatever it finds."

[[check.items.options]]
text = "a bounty program, under published rules"
correct = true
why = "A bounty program invites outside researchers to test under set rules, and rewards valid findings; it sits on top of a disclosure policy. Taught in Reporting and disclosure (Assets and vulnerabilities)."

[[check.items.options]]
text = "a credentialed vulnerability scan every week"
why = "A scan is the retailer's own tool, looking only for known flaws."

[[check.items]]
label = "Item 9"
question = """A shire council's analysts want one screen, always open, showing current alerts, failed sign-ins and each site's firewall status, changing as things happen.

Which fits BEST?"""
hint = "they want it as it happens, not afterwards (see Monitoring)."

[[check.items.options]]
text = "a SIEM dashboard, refreshed as events come in"
correct = true
why = "A dashboard is the live view analysts keep open, fed by the SIEM. Taught in Monitoring activities (Monitoring)."

[[check.items.options]]
text = "a weekly report summarising the week's alerts"
why = "Reports summarise for managers and auditors afterwards; this team wants it live."

[[check.items.options]]
text = "an archive of older logs, kept on write-once storage"
why = "Archiving keeps old logs safe from change, far from a live screen."

[[check.items.options]]
text = "a SCAP scan of each site's firewall settings"
why = "A SCAP scan scores settings against a checklist on a schedule; it isn't a live view of alerts."

[[check.items]]
label = "Item 10"
question = """A council's staff reuse a handful of passwords across twenty suppliers' websites, none of which offers single sign-on. Compromised credential monitoring has just found three of those passwords on a breach list.

Which control BEST deals with the reuse for the long term?"""
hint = "the problem is one password opening many sites. Which option ends that? (See Identity and access.)"

[[check.items.options]]
text = "a rule forcing every password to change monthly"
why = "Monthly changes keep reused passwords reused, and push people to predictable patterns."

[[check.items.options]]
text = "complexity rules: a symbol, a digit, a capital"
why = "Complexity doesn't stop reuse; a complex password reused everywhere falls with the first breach."

[[check.items.options]]
text = "a password manager, a unique password per site"
correct = true
why = "A manager makes and remembers a long, different password for each site, so one breach opens one site. Taught in Strong passwords (Security basics) and Password policy (Identity and access)."

[[check.items.options]]
text = "single sign-on, so one strong password covers all"
why = "It would help, but these sites don't offer it."

[[check.items]]
label = "Item 11"
question = """A hospital's automation runs at 2 am daily. It compares every host's configuration with the signed-off build, reverts anything that differs, and logs each revert. Before this, drift was found only at the yearly audit.

Which intended outcome does it show MOST directly?"""
hint = "what does the job make true every morning? (See Automation and orchestration.)"

[[check.items.options]]
text = "reduced downtime, as servers fail less often"
why = "Nothing says servers fail less; it's about settings matching."

[[check.items.options]]
text = "enforcing baselines, every server, each night"
correct = true
why = "Putting each setting back to the approved baseline, every night, is enforcing baselines. Taught in Why automate (Automation and orchestration)."

[[check.items.options]]
text = "time saving, since the yearly audit is shorter"
why = "It may save time, but what it MOST directly does is hold settings to the baseline."

[[check.items.options]]
text = "more proactivity, finding threats before alerts"
why = "Proactivity is finding problems before anyone reports them; this restores known settings."

[[check.items]]
label = "Item 12"
question = """A copy of a confidential report turns up on a public site. The firm's analyst opens the copy's document properties: they name the account that created it, the computer it was saved on, and when it was made and last edited.

What is she reading?"""
hint = "she has only the leaked copy itself (see Incidents and investigations)."

[[check.items.options]]
text = "the document tool's application log on the server"
why = "An application log is kept by the tool on the firm's side, not inside the leaked copy."

[[check.items.options]]
text = "a packet capture of the file leaving the firm's network"
why = "A capture records traffic crossing the network; she has only the file."

[[check.items.options]]
text = "flow records of the firm's traffic going out"
why = "Flow records give who talked to whom and how much, never a file's author."

[[check.items.options]]
text = "metadata: details the file carries about itself"
correct = true
why = "Facts stored with the file, such as its author and times, are metadata, and travel with every copy. Taught in Investigation sources (Incidents and investigations)."
+++
# Practice round two

## Concept

Twelve practice items in the exam's style, from domains 3.0 and 4.0: five on **Security Architecture** and seven on **Security Operations**, the exam's heaviest domain.

As in round one, they're written fresh for this course, not taken from the exam, and this isn't a timed mock exam. Each option's line names the lesson that taught it.

Operations items often describe a team's problem and ask for a tool or a step. Name the problem in your own words first, then look for the option built for it, not one that merely sounds related.

## Example

A dental practice wants to know the moment its backup job fails, not at the end of the month. Which fits BEST: a monthly report, or an alert from its monitoring?

"The moment" rules out anything after the fact: an **alert**.

## Try it

Pick an answer for each item; items 1 and 7 have two right options. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your picks.

## Hint

Say what the organisation is trying to fix in four words, then find the option that fixes exactly that.

## Check

Practice in the exam's style, not a mock exam. Twelve items, checked on their own; the right options are marked in the front matter, each with a line on why. The objective and home lesson each item tests:

| Item | Objective | Taught in |
|---|---|---|
| 1 | 3.1 | Cloud architecture (Architecture choices) |
| 2 | 3.2 | Service account management (Securing the architecture) |
| 3 | 3.3 | Tokenisation and de-identification (Protecting data) |
| 4 | 3.4 | Incremental restore (Resilience and recovery) |
| 5 | 3.4 | MTBF and MTTR (Resilience and recovery) |
| 6 | 4.1 | Endpoints and network access (Hardening and containment) |
| 7 | 4.2 | Running the asset life cycle (Assets and vulnerabilities) |
| 8 | 4.3 | Reporting and disclosure (Assets and vulnerabilities) |
| 9 | 4.4 | Monitoring activities (Monitoring) |
| 10 | 4.5 | Password policy (Identity and access) |
| 11 | 4.6 | Why automate (Automation and orchestration) |
| 12 | 4.8 | Investigation sources (Incidents and investigations) |
