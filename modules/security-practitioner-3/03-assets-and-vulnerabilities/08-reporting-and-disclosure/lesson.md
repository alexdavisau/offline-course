+++
key = "reporting-and-disclosure"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """A researcher overseas has found that the tracking site shows a stranger's delivery address if you change one digit in a tracking link. She emails the address in Larkspur's `security.txt`, but won't send the details until she knows Larkspur won't take legal action against her, and how long it will take before she may publish.

What would answer both her questions?"""
hint = "she already knows where to write. Which document sets the terms for people outside who report a flaw?"

[[check.items.options]]
text = "an `Expires` line in Larkspur's `security.txt`, with a date within the year"
why = "Expires says how long the file itself can be trusted; it promises nothing about how Larkspur treats a finder."

[[check.items.options]]
text = "a responsible disclosure policy, linked from the file's `Policy` line"
correct = true
why = "The policy sets the scope, how to report, the time Larkspur takes to fix before publication, and a promise not to act against good-faith finders: both her questions."

[[check.items.options]]
text = "a bounty program, paying a reward for each valid tracking-site report"
why = "A reward isn't a promise of safety or a timeline; a bounty program runs on top of a disclosure policy, which sets those terms."

[[check.items.options]]
text = "an internal report of the flaw to Tom and Ana, with its severity"
why = "Internal reporting gets the flaw fixed inside Larkspur, but tells the researcher nothing."

[[check.items]]
label = "Item 2"
question = """Sam's draft, served at `https://larkspur-freight.example/security.txt` (long lines wrapped to fit):

```
Contact: mailto:security@
  larkspur-freight.example
Policy: https://larkspur-
  freight.example/disclosure
Preferred-Languages: en
```

What must change for the file to follow the standard, RFC 9116?"""
hint = "two of the standard's rules are about every file, whatever else it says. Which does Sam's draft break?"

[[check.items.options]]
text = "add an `Encryption` line, linking to a public key that finders can use for private reports"
why = "Encryption is optional: useful, but its absence doesn't break the standard."

[[check.items.options]]
text = "add an `Acknowledgments` line, linking to a page thanking the people who reported flaws"
why = "Acknowledgments is optional, like Policy and Preferred-Languages."

[[check.items.options]]
text = "add an `Expires` line, and serve the file under `/.well-known/` as well or instead"
correct = true
why = "Expires is required (exactly once, best under a year ahead), and a website must publish the file at /.well-known/security.txt; the top-level path is only an extra."

[[check.items.options]]
text = "remove the `Policy` and `Preferred-Languages` lines, since the file may hold only `Contact`"
why = "Policy and Preferred-Languages are fields the standard defines; Contact is required, not the only one allowed."
+++
# Reporting and disclosure

## Concept

**Reporting** sends what's found to people who can act on it.

- **Internal**: findings and their status go to asset owners and management, often as a regular report (open findings by severity, the overdue count); and staff need a clear way to report a weakness they notice.
- **External**: people outside who find a flaw in your systems need a safe way in.
  - A **responsible disclosure policy** says what's in scope, how to report, how long you take to fix before the finder publishes, and that you won't act against someone working in good faith.
  - A **bounty program** adds rewards for valid findings; it needs that policy, and a team to sort the reports.
  - **`security.txt`** (RFC 9116) is a small file a website publishes at `/.well-known/security.txt`. `Contact` and `Expires` are required; `Policy` can point to the disclosure policy.

## Example

A dental practice's monthly report to its owner lists open findings by severity, and the two that have passed their deadline, each with the name of the person who answers for it.

That's **internal reporting**: the people who can fund or force a fix see what's waiting.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | A researcher asking for safety and a timeline before she reports |
| 2 | What Sam's `security.txt` draft lacks |

Item 1: a responsible disclosure policy, linked from `security.txt`, is the only right pick. A bounty program is the tempting trap (a reward, but no promise or timeline of its own); an Expires line is about the file; internal reporting doesn't reach her.

Item 2: adding Expires and serving the file under `/.well-known/` is the only right pick. Encryption is the tempting trap (common, but optional); Acknowledgments is optional; Policy and Preferred-Languages are allowed fields.
