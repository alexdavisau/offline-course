+++
key = "remediate-and-verify"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The handheld scanners' sync service has a flaw (CVSS 8.1) that any device on the depot Wi-Fi can reach. The maker's fix is due in March, and nothing can be changed on the scanners until then. Only the depot sync server ever needs to talk to that service. Ben looks after the scanners.

Which response fits Larkspur's policy?"""
hint = "no patch is possible yet. Could anything stop the flaw being reached in the meantime, and what makes an exception more than a shrug?"

[[check.items.options]]
text = "record an exception owned by Ben that stays open until the maker publishes a fix, whenever that turns out to be"
why = "An exception needs an expiry date, and this one has none; nor does it do anything to stop the flaw being reached for months."

[[check.items.options]]
text = "mark the finding as a false positive, so its fix deadline stops counting down until March"
why = "The flaw is real, so calling it a false positive hides it: the queue loses a real risk."

[[check.items.options]]
text = "install the maker's latest firmware for the scanners, released last year, as the patch"
why = "Last year's firmware is what's already there or older; the fix doesn't exist until March."

[[check.items.options]]
text = "let only the sync server reach the service, under an exception Ben owns that ends when the fix ships"
correct = true
why = "Blocking everyone but the sync server is a compensating control: the flaw can't be reached from the Wi-Fi. The exception records the leftover risk, with an owner and an end date."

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

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A scanner flaw with no fix until March |
| 2 | Evidence that a patch worked |

Item 1: letting only the sync server reach the service, under an exception Ben owns that ends when the fix ships, is the only right pick: a compensating control plus an exception with an owner and an end. The open-ended exception is the tempting trap (no expiry, and nothing stops the flaw being reached); a false positive hides a real flaw; old firmware isn't a fix.

Item 2: a credentialed rescan without finding 115 is the only right pick. The install log is the tempting trap (installed isn't fixed); an uncredentialed rescan couldn't see the flaw in the first place; the advisory isn't about Larkspur's server.
