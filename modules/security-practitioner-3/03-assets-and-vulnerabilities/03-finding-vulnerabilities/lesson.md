+++
key = "finding-vulnerabilities"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Sam's monthly scan of booking's three servers shows open ports, the web server's banner and the TLS versions, and nothing about the packages installed on them. The servers are built from a locked image: Sam won't add software to them before next quarter's rebuild.

He needs this month's report to list the out-of-date packages. What should he change?"""
hint = "the scan only sees what a stranger on the network sees. Which change lets it look inside, within Sam's limit on new software?"

[[check.items.options]]
text = "install a scanning agent on each server, so it can report its own packages"
why = "An agent would see the packages, but it's new software on a locked image, which Sam won't add before the rebuild."

[[check.items.options]]
text = "give the scan a read-only account that can sign in to each server"
correct = true
why = "A credentialed scan signs in and reads the installed packages and their versions, and installs nothing."

[[check.items.options]]
text = "turn on CSPM for the cloud account that the three servers run in"
why = "CSPM checks the cloud account's settings, such as public storage or open admin ports, not the packages inside each server."

[[check.items.options]]
text = "run the same scan every night instead of once a month, to catch more"
why = "Scanning more often from outside still sees only ports and banners: it's the same view, more often."

[[check.items]]
label = "Item 2"
question = """A pen tester's report names a server at `10.20.8.14` with a web admin page that still has its default password. Sam's scans cover every address in Larkspur's asset inventory, and `10.20.8.14` isn't in it: someone set the box up for a test two years ago and forgot it.

What would have put it in Sam's scans long before the pen test?"""
hint = "the scans looked deep enough at what they were given. What decides which addresses they're given?"

[[check.items.options]]
text = "credentialed scanning, so each scan signs in and checks each host more deeply"
why = "Deeper scans of the listed hosts still skip a host that isn't on the list."

[[check.items.options]]
text = "CSPM, so the settings in Larkspur's cloud account are checked all the time"
why = "10.20.8.14 is an inside address on Larkspur's own network, not something in the cloud account."

[[check.items.options]]
text = "a source code review of the admin page's code before it was ever installed"
why = "Code review finds flaws in code; it doesn't find a forgotten server or its default password."

[[check.items.options]]
text = "IPAM, so the list of addresses to scan comes from what's really in use"
correct = true
why = "IP address management records every address handed out or seen on the network, so a forgotten box shows up and can be added to the scan list."

[[check.items]]
label = "Item 3"
question = """Booking's servers pass every credentialed scan. Last week Sam found that a storage bucket in the same cloud account, holding the nightly booking exports, could be read by anyone with its link. It had been like that since March.

Which method would have flagged the bucket within a day of the change?"""
hint = "the servers are fine; the bucket is a setting of the cloud account itself. Which method watches those settings?"

[[check.items.options]]
text = "CSPM, checking the cloud account's own settings against a baseline"
correct = true
why = "Cloud security posture management compares the account's settings with a baseline continuously, and a bucket open to anyone is one of the first things it flags."

[[check.items.options]]
text = "a source code review of the booking app before each new release"
why = "The app's code didn't open the bucket; a setting in the cloud account did, and code review never looks there."

[[check.items.options]]
text = "an agent on each of the three servers, reporting from wherever they run"
why = "The agents report on the servers, which were fine; the bucket isn't a server."

[[check.items.options]]
text = "IPAM, recording every address the booking servers and the bucket use"
why = "Knowing an address doesn't say who may read what's behind it: the problem is a permission setting."
+++
# Finding vulnerabilities

## Concept

**Identification** is finding weaknesses before attackers do. The exam names four methods:

- **Scanning** compares what's installed and listening with known flaws. An **uncredentialed** scan sees what a stranger sees: open ports and banners. A **credentialed** scan signs in and reads installed versions and settings, so it finds far more. An **agent** (software on the device) reports from wherever the device is; **agentless** scanning reaches out over the network and installs nothing.
- **IPAM** (IP address management) records every address in use, so the scan list comes from what's really there.
- **CSPM** (cloud security posture management) checks cloud accounts' settings against a baseline: public storage, open admin ports, logging switched off.
- **Source code review**: people, helped by static analysis, read the code for flaws no scanner sees, such as a missing permission check.

This course reads scan reports; running a scanner needs written permission.

## Example

A local council scans its library kiosks. The uncredentialed scan shows port 443 open and nothing else. The credentialed scan, signing in with a read-only account, lists an out-of-date PDF reader on every kiosk: the same machines, far more seen.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Seeing booking's packages without adding software |
| 2 | A forgotten test server no scan reached |
| 3 | A cloud storage bucket open to anyone |

Item 1: a credentialed scan (a read-only account that can sign in) is the only right pick. An agent is the tempting trap: it would see the packages, but it's new software on a locked image. CSPM checks the cloud account's settings, and scanning more often from outside sees the same ports and banners.

Item 2: IPAM is the only right pick: the scan list came from the inventory, and the box wasn't in it. Credentialed scanning is the tempting trap (deeper, not wider); CSPM covers the cloud account, and code review finds flaws in code.

Item 3: CSPM is the only right pick: the open bucket is a setting of the cloud account. Code review is the tempting trap (the app didn't open it); agents report on the servers, and IPAM records addresses, not permissions.
