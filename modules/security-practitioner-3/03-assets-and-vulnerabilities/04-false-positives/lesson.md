+++
key = "false-positives"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Monday's uncredentialed scan of the tracking web server reports:

```
host     WEB-TRK-01, port 443
banner   webd/2.4.1
finding  path traversal in webd
fixed in 2.4.3
```

Ana signs in and checks the installed package:

```
$ pkg info webd
version  2.4.1-4
changes  2.4.1-4: path traversal
         fix taken from 2.4.3
```

How should Larkspur record this finding?"""
hint = "the scanner read a version number. Ana read what's actually in that version. Is the flaw there?"

[[check.items.options]]
text = "a true positive: 2.4.1 is older than 2.4.3, the first fixed version"
why = "The number is older, but 2.4.1-4 carries the fix, taken back from 2.4.3: the flaw isn't there."

[[check.items.options]]
text = "a true negative: the flaw isn't there, so the scanner got it right"
why = "A true negative means nothing was reported and nothing was there. Here the scanner did report a flaw."

[[check.items.options]]
text = "a false positive: the fix is in, though the version number didn't change"
correct = true
why = "The scanner reported a flaw that isn't there: the maker backported the fix into 2.4.1-4. Record it with Ana's evidence, so the next scan's repeat doesn't start the work again."

[[check.items.options]]
text = "a false negative: the scanner missed the version that's really installed"
why = "A false negative is a real flaw the scan didn't report. This scan reported a flaw that isn't there."

[[check.items]]
label = "Item 2"
question = """On 30 October a scan found a critical flaw in a package on all three booking servers. On 2 November Sam patched BKG-01 and BKG-02; BKG-03 was mid-way through a busy sale, so his change log says it was skipped. This morning's credentialed rescan:

```
host    sign-in  findings
BKG-01  ok       0
BKG-02  ok       0
BKG-03  failed   0
```

What is BKG-03's line?"""
hint = "what could the scanner see on a server it couldn't sign in to, and is the flaw still there?"

[[check.items.options]]
text = "a true negative: the rescan reported no findings for it"
why = "The rescan couldn't sign in, so it never looked at BKG-03's packages; and the change log says the patch was skipped."

[[check.items.options]]
text = "a false negative: the flaw is there, and the rescan couldn't see it"
correct = true
why = "BKG-03 was skipped, so the flaw is still there, but a credentialed scan that can't sign in reports nothing: silence, not safety."

[[check.items.options]]
text = "a false positive: the scanner reported a problem with the sign-in"
why = "A failed sign-in is a fault in the scan, not a finding about a flaw; and the flaw it should have found is real."

[[check.items.options]]
text = "a true positive: the failed sign-in shows something is wrong on BKG-03"
why = "A true positive is a real flaw the scan reported. This scan reported no flaw on BKG-03 at all."
+++
# Confirming findings

## Concept

A scanner's finding is a claim, not a fact. Each one lands in one of four boxes:

| | Flaw there | Not there |
|---|---|---|
| **Reported** | true positive | **false positive** |
| **Not reported** | **false negative** | true negative |

A **false positive** wastes a fix on nothing. A **false negative** is worse: silence that looks like safety.

Many false positives come from banner checks: some makers **backport** a fix into the old version, so the number stays while the flaw goes. Many false negatives come from scans that didn't really look: a missed host, or a credentialed scan that couldn't sign in and still says "0 findings".

So **confirm** before you fix or close: check the installed package and its change notes, and check that the scan actually got in.

## Example

A sports club's scanner flags its website for a forum plugin at version 2.0, fixed in 2.1. The club's admin signs in: the plugin page says 2.0, and the maker's notes mention no backported fix.

It's a **true positive**, confirmed, so it goes into the fix queue.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A banner older than the fixed version, and the package's own notes |
| 2 | A clean rescan line for a server that was skipped |

Item 1: a false positive is the only right pick: the fix was backported into 2.4.1-4. A true positive is the tempting trap (it trusts the number); a true negative needs nothing to have been reported; a false negative is a missed real flaw.

Item 2: a false negative is the only right pick: the patch skipped BKG-03 and the scan couldn't sign in, so a real flaw went unreported. A true negative is the tempting trap (it trusts "0"); the failed sign-in isn't a finding, so it's neither a false nor a true positive.
