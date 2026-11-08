+++
key = "remediate-and-verify"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The handheld scanners run a sync service with a flaw (CVSS 8.1) that any device on the depot Wi-Fi can reach. The scanners sync with one machine, the depot sync server. The maker's fix is due in March, and nothing on the scanners can change until then. Ben looks after the scanners.

Which response fits Larkspur's policy?"""
hint = "no patch is possible yet. Where does the flaw live, and what would stop other devices reaching it?"

[[check.items.options]]
text = "record an exception Ben owns until 31 March, and check the maker's site each week for the fix"
why = "The exception has an owner and a date, but nothing changes in the meantime: for five months every device on the Wi-Fi can still reach the flaw."

[[check.items.options]]
text = "change the depot Wi-Fi password, under an exception Ben owns until 31 March"
why = "Staff devices get the new password and rejoin, so everything on the Wi-Fi can still reach the service: nothing narrows who can talk to it."

[[check.items.options]]
text = "let only the scanners reach the sync server, under an exception Ben owns until 31 March"
why = "That guards the sync server, but the flaw is in the scanners' service: every other device on the Wi-Fi can still reach the scanners."

[[check.items.options]]
text = "let only the sync server reach the scanners, under an exception Ben owns until 31 March"
correct = true
why = "Only the one machine that needs the service can reach it: a compensating control. The exception records the leftover risk, with an owner and a date to look again."

[[check.items]]
label = "Item 2"
question = """Ana patched the tracking web server yesterday for finding 115, a high flaw reported by the weekly credentialed scan, and closed the ticket. Tom asks for evidence that the fix worked.

Which is evidence?"""
hint = "an install that ran isn't the same as a flaw that's gone. Which check looks for the flaw itself, the way it was found?"

[[check.items.options]]
text = "a credentialed rescan of the server that no longer reports finding 115"
correct = true
why = "Verification repeats the check that found the flaw: the same credentialed scan, now without the finding."

[[check.items.options]]
text = "the package manager's log, showing that the update installed with no errors"
why = "It shows something was installed, not that the flaw is gone: the wrong package, or a service never restarted, would leave it open."

[[check.items.options]]
text = "an uncredentialed rescan of the server that reports no findings at all"
why = "An uncredentialed scan can't see installed packages, so it couldn't see this flaw before either: its silence proves nothing."

[[check.items.options]]
text = "the maker's advisory, saying that the new version fixes this flaw"
why = "The advisory says what the new version should do, not what's running on Larkspur's server."

[[check.items]]
label = "Item 3"
question = """Finding 113 on the tracking web server is a medium (CVSS 5.0), so it sits low in the queue. This week's pen test report shows how the testers used it: it leaked a stored password, which signed them in to BKG-01, where they read booking records.

How should the pen test report change 113's place in the queue?"""
hint = "a CVSS score rates one flaw on its own. What did the testers show that a score can't?"

[[check.items.options]]
text = "leave it where it is: the queue runs by CVSS score, and 5.0 is a medium"
why = "CVSS rates the flaw on its own. The report shows what the score can't: this medium is the first step of a working path to customer data."

[[check.items.options]]
text = "leave it where it is until the next scan confirms what the testers found"
why = "The pen test is the confirmation: the testers used the flaw. A scan can't show the chain, and waiting leaves a proven way in open."

[[check.items.options]]
text = "move it up beside the criticals, since the testers proved it opens a way in"
correct = true
why = "Pen test report review moves findings by what an attacker can really do: 113 opened the path, so it's fixed with the urgency of what it leads to."

[[check.items.options]]
text = "move BKG-01's findings up instead, since that's where booking data was read"
why = "BKG-01 is where the data sat, but 113 is how the testers got in: leave it open and the same path still works."
+++
# Remediate and verify

## Concept

**Remediation** is how a finding gets dealt with:

- **patch**: install the fix the maker released;
- **configuration change**: switch off the weak setting or feature, such as an old TLS version or a default account;
- **compensating control**: when neither is possible yet, block the way in (a firewall rule, segmentation, a WAF rule) so the flaw can't be reached;
- **exception**: a written acceptance of the risk for now, with an **owner** who answers for it, a reason and an **expiry date** when it's looked at again. Without an expiry, an exception quietly becomes forever.

**Verification** proves the fix worked: **rescan** the way the flaw was found (credentialed, if that's how) and confirm the finding is gone. An **audit** spot-checks closed tickets against that evidence. A closed ticket or an install log shows only that someone did something.

## Example

A vet clinic's scan finds its booking website still accepts an old TLS version. The web software is current, so there's nothing to patch: the fix is a setting. The clinic switches the old version off (a **configuration change**), rescans, and the finding is gone: **verified**.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A scanner flaw with no fix until March |
| 2 | Evidence that a patch worked |
| 3 | A pen test report on a medium finding |

Item 1: letting only the sync server reach the scanners, under an exception Ben owns until 31 March, is the only right pick: a compensating control plus an exception with an owner and a date. Guarding the sync server is the tempting trap (the flaw is on the scanners); the dated exception alone leaves the flaw reachable; a new Wi-Fi password still lets every staff device reach it.

Item 2: a credentialed rescan without finding 115 is the only right pick. The install log is the tempting trap (installed isn't fixed); an uncredentialed rescan couldn't see the flaw in the first place; the advisory isn't about Larkspur's server.

Item 3: moving 113 up beside the criticals is the only right pick: the report shows it opens a real path to booking data. Ordering by CVSS alone is the tempting trap; waiting for a scan ignores that the testers already proved it; fixing BKG-01 instead leaves the way in open.
