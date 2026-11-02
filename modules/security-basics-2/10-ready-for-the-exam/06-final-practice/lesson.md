+++
key = "final-practice"
work_area = "answer"
project = true
builds_on = ["the-exam-format", "domains-and-weights", "read-the-question", "after-you-pass", "practice-round"]
revision = 2

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = "An analyst uses customers' purchase histories, collected to deliver their orders, to build marketing profiles the customers were never told about. Which is MOST at stake?"
hint = "the data is used for a purpose people weren't told about."

[[check.items.options]]
text = "availability"

[[check.items.options]]
text = "privacy"
correct = true
why = "The data never leaves the company, but it's used for a purpose the customers weren't told about: that's privacy."

[[check.items.options]]
text = "integrity"

[[check.items.options]]
text = "accounting"

[[check.items]]
label = "Item 2"
question = "A scan finds a known weakness in a company's web server, and the team patches it within the week. Which does the patching show?"
hint = "finding the weakness was one half; this is the other."

[[check.items.options]]
text = "due diligence"

[[check.items.options]]
text = "risk transfer"

[[check.items.options]]
text = "due care"
correct = true
why = "Patching a known weakness is doing something about it, which is due care; finding it was due diligence."

[[check.items.options]]
text = "residual risk"

[[check.items]]
label = "Item 3"
question = "A document says: \"Every company laptop must use full-disk encryption with an approved method.\" It is mandatory and specific. Which type of document is it?"
hint = "mandatory and specific, but not step by step."

[[check.items.options]]
text = "a standard"
correct = true
why = "A specific, mandatory requirement that supports a policy is a standard."

[[check.items.options]]
text = "a guideline"

[[check.items.options]]
text = "a procedure"

[[check.items.options]]
text = "a policy"

[[check.items]]
label = "Item 4"
question = "Which backup setup BEST protects a firm's files against ransomware?"
hint = "ransomware reaches everything connected."

[[check.items.options]]
text = "a second disk that mirrors the first, live"

[[check.items.options]]
text = "nightly copies to a drive that stays plugged in"

[[check.items.options]]
text = "hourly copies to a folder on the same server"

[[check.items.options]]
text = "three copies on two kinds of storage, one off site and one offline"
correct = true
why = "Ransomware scrambles everything it can reach, so the 3-2-1 copies with one offline survive it."

[[check.items]]
label = "Item 5"
question = "Which BEST encourages staff to report suspicious emails quickly?"
hint = "what makes the next person report quickly, too?"

[[check.items.options]]
text = "a one-click report button, and thanks for every report, even false alarms"
correct = true
why = "Reporting that is easy and thanked, never punished, is what makes people report straight away."

[[check.items.options]]
text = "a fine for anyone who clicks a bad link"

[[check.items.options]]
text = "a two-hour lecture once a year"

[[check.items.options]]
text = "naming the people who click in the staff newsletter"

[[check.items]]
label = "Item 6"
question = "A developer can write code changes and release them to the live system with nobody reviewing them. Which control BEST addresses this?"
hint = "one person shouldn't complete a risky task alone."

[[check.items.options]]
text = "least privilege"

[[check.items.options]]
text = "separation of duties"
correct = true
why = "Splitting writing and releasing between different people means no one person can complete the risky task alone."

[[check.items.options]]
text = "multi-factor authentication"

[[check.items.options]]
text = "a stronger password"

[[check.items]]
label = "Item 7"
question = "Three months after a contractor's contract ended, the contractor's account still works. Which step of the identity life cycle was missed?"
hint = "the contract ended: which event in a person's time at a company is that?"

[[check.items.options]]
text = "joiner"

[[check.items.options]]
text = "mover"

[[check.items.options]]
text = "leaver"
correct = true
why = "The contractor left, and deprovisioning a leaver's access promptly is the step that was missed."

[[check.items.options]]
text = "authentication"

[[check.items]]
label = "Item 8"
question = "Which port's service should be replaced, because it sends logins across the network unencrypted?"
hint = "look for the old, unencrypted remote login service."

[[check.items.options]]
text = "22"

[[check.items.options]]
text = "443"

[[check.items.options]]
text = "53"

[[check.items.options]]
text = "23"
correct = true
why = "Port 23 is Telnet, the old remote login that sends everything unencrypted, so it should be replaced by SSH."

[[check.items]]
label = "Item 9"
question = "A company's customer records in a SaaS app are exposed because a staff member set a report to \"public\". Who is responsible?"
hint = "some things are the customer's whatever the service model."

[[check.items.options]]
text = "the SaaS provider"

[[check.items.options]]
text = "the company"
correct = true
why = "Data, who can access it and settings are always the customer's, whatever the service model."

[[check.items.options]]
text = "both equally"

[[check.items.options]]
text = "nobody: it was an accident"

[[check.items]]
label = "Item 10"
question = "A café shows two Wi-Fi networks with the same name. One appeared this morning, and it has no password. What is the new one MOST likely to be?"
hint = "a fake access point with a familiar name."

[[check.items.options]]
text = "an evil twin"
correct = true
why = "A fake access point with a familiar name, set up to capture what people send, is an evil twin."

[[check.items.options]]
text = "a DMZ"

[[check.items.options]]
text = "a VLAN"

[[check.items.options]]
text = "a site-to-site VPN"

[[check.items]]
label = "Item 11"
question = "Which stage of incident response happens before any incident at all?"
hint = "it's done before anything goes wrong."

[[check.items.options]]
text = "detection and analysis"

[[check.items.options]]
text = "containment, eradication and recovery"

[[check.items.options]]
text = "post-incident activity"

[[check.items.options]]
text = "preparation"
correct = true
why = "Preparation (the plan, the people, the tools and the training) is ready before anything happens."

[[check.items]]
label = "Item 12"
question = "A server's operating system has reached end of support, and the server can't be replaced for six months. What's the BEST step meanwhile?"
hint = "if it can't be fixed or replaced, limit what can reach it."

[[check.items.options]]
text = "keep using it as normal"

[[check.items.options]]
text = "switch it off, with no plan for what it did"

[[check.items.options]]
text = "isolate it on its own segment and watch it closely"
correct = true
why = "An asset past end of support that can't be replaced yet should be isolated and watched closely."

[[check.items.options]]
text = "give it a public address so it's easier to manage"

[[check.items]]
label = "Stretch: item 13"
question = "At which OSI layer do TCP and UDP work?"
hint = "TCP and UDP deliver data between programs."
optional = true

[[check.items.options]]
text = "2"

[[check.items.options]]
text = "3"

[[check.items.options]]
text = "4"
correct = true
why = "TCP and UDP deliver data between programs, which is layer 4, transport."

[[check.items.options]]
text = "7"
+++
# Project: final practice

## Concept

This is the chapter's project, and the last in the course. There's no new idea in it. Twelve practice items across all five domains, roughly in the exam's proportions, plus one stretch item.

Like the practice round, these are written fresh for this course in the exam's style. They aren't real exam questions, and this isn't a timed mock exam.

## Example

One item, worked through:

Which of these is a physical control: (a) a firewall rule, (b) a lock on the server room door, (c) an acceptable use policy, (d) a log review?

A firewall rule and a log review are technical; a policy is administrative. A lock is physical: you would pick **b**.

## Try it

Pick an answer for each item. The stretch item is optional, and the project passes without it. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your answers.

## Hint

For each item, find the key word (BEST, MOST, FIRST), strike out the answers that are clearly wrong, then pick the best of what's left.

## Check

Practice in the exam's style, not a mock exam. Twelve required one-answer questions and one stretch, each checked on its own; the correct option of each is marked in the front matter, with a line on why. The domain and home lesson each item tests:

| Item | Domain | Home lesson |
|---|---|---|
| 1 | 1 | Privacy is not the same as security |
| 2 | 1 | Due diligence and due care |
| 3 | 1 | Policies, standards, procedures and guidelines |
| 4 | 2 | Backups that survive |
| 5 | 2 | Security is everyone's job |
| 6 | 3 | Separation of duties |
| 7 | 3 | Joiners, movers and leavers |
| 8 | 4 | Ports and protocols |
| 9 | 4 | Who secures what in the cloud |
| 10 | 4 | Wi-Fi and Bluetooth |
| 11 | 5 | Responding to an incident |
| 12 | 5 | Know what you have |
| 13 (stretch) | 4 | Networks work in layers |

Each letter is the correct option three times. No item repeats a Try it from either part.

It draws on: How the exam works; The five domains; Read the question; After you pass; Practice round; and, through its items, the lessons in the table.
