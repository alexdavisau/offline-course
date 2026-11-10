+++
key = "threat-hunting"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """An external advisory warns that attackers are adding hidden admin accounts to the router model Larkspur's depots use, and lists the account names they pick. Nothing at Larkspur has raised an alarm. Tom spends the afternoon reading six months of the depot routers' saved configurations for those names.

What is Tom doing?"""
hint = "nothing has fired, and he isn't looking for a weakness to patch: he's looking for signs that someone is already in."

[[check.items.options]]
text = "a vulnerability scan"
why = "A vulnerability scan looks for weaknesses an attacker could use. Tom is looking for signs an attacker already used one."

[[check.items.options]]
text = "alert tuning"
why = "Tuning changes when existing rules fire. Tom isn't changing a rule; he's searching old configurations."

[[check.items.options]]
text = "triage"
why = "Triage sorts alerts that have already fired. Nothing has fired here."

[[check.items.options]]
text = "threat hunting"
correct = true
why = "Searching for an attacker on a hypothesis (here, the advisory's account names), before any alarm, is threat hunting."

[[check.items]]
label = "Item 2"
question = """Four jobs on the security team's list this week. Which one is threat hunting?"""
hint = "three of them react to something that already happened or check for weaknesses. Which one starts from a guess about where an attacker might hide?"

[[check.items.options]]
text = "Sam, guessing malware might pose as svchost.exe, lists every copy outside System32"
correct = true
why = "Sam starts from a hypothesis about how an intruder would hide and searches for it with no alert to prompt him: threat hunting."

[[check.items.options]]
text = "Hugo's team works through the overnight alerts, the worst first"
why = "Working through alerts that fired, in order of severity, is triage."

[[check.items.options]]
text = "Tom rewrites the impossible-travel rule so it stops firing for staff on mobile data"
why = "Changing when a rule fires, to cut false positives, is alert tuning."

[[check.items.options]]
text = "Sam runs Thursday's scheduled scan of every server for missing operating system patches"
why = "A scan for missing patches finds weaknesses, not intruders already inside."

[[check.items]]
label = "Item 3"
question = """Sam's hunt finds nothing: every svchost.exe on the office PCs is in System32, where it belongs.

What should the hunt leave behind?"""
hint = "the search worked once by hand. How does it keep working without Sam?"

[[check.items.options]]
text = "nothing more, as a hunt that finds no intruder has failed"
why = "A hunt that finds nothing still tells you something, and its search can keep running."

[[check.items.options]]
text = "a calendar reminder to repeat the same search by hand each month"
why = "Doing it again by hand works only when someone remembers. A rule runs every minute."

[[check.items.options]]
text = "a detection rule that raises an alert if a copy runs elsewhere"
correct = true
why = "Turning the hunt's search into a detection rule means the next copy outside System32 raises an alert by itself."

[[check.items.options]]
text = "a vulnerability report that lists every PC the search covered"
why = "The hunt wasn't looking for weaknesses, and a list of PCs searched catches nothing in future."
+++
# Threat hunting

## Concept

**Threat hunting** means searching for an attacker who is already inside, before any alert says so. It starts from a **hypothesis**: a guess about what an intruder would leave, often taken from an **advisory** (external, from a government agency or vendor; or internal, from your own team) or from threat intelligence.

It isn't the same as its neighbours:

- **Triage** (Security basics) sorts alerts that have already fired.
- **Tuning alerts** (part 3) changes when existing rules fire.
- A **vulnerability scan** finds weaknesses an attacker could use, not one who has.

A hunt that finds nothing isn't wasted. Its search becomes a **detection rule**, so next time nobody has to look.

## Example

A council's IT team reads a national advisory listing the sender domains of a phishing campaign. No alert has fired, so they search a year of mail logs for those domains. They find none, and add a rule that alerts if one ever appears.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Reading router configurations for an advisory's account names |
| 2 | Which of four weekly jobs is hunting |
| 3 | What a hunt that finds nothing leaves behind |

Item 1: threat hunting is the only right pick. A vulnerability scan is the tempting trap, since an advisory often means patching, but Tom is looking for an intruder, not a weakness. Triage and alert tuning both start from rules that already exist.

Item 2: Sam's svchost.exe search is the only right pick. The overnight alerts are triage, the rewritten rule is alert tuning, and the patch scan finds weaknesses.

Item 3: a detection rule is the only right pick. A monthly reminder is the tempting trap: it repeats the hunt, but only when someone remembers. A hunt that finds nothing hasn't failed, and a list of PCs searched catches nothing.
