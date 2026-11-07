+++
key = "technical-considerations"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last month Sam chose an open-source dashboard for the depots' scanners over a vendor's paid one. Larkspur has no support contract for it.

On Monday a serious flaw in the dashboard is published. On Tuesday its project posts a fixed version on its website, free to download. On Friday Larkspur's dashboard is still on the old version.

Which consideration did Larkspur weigh too lightly?"""
hint = "the fix existed from Tuesday. Whose job was it to put it on Larkspur's server?"

[[check.items.options]]
text = "proprietary vs open source: anyone could read the code and find the flaw"
why = "Readable code is how the flaw was found and fixed in a day. The fix was there; it wasn't installed."

[[check.items.options]]
text = "responsibility: only Larkspur was going to install the fix"
correct = true
why = "With open source and no support contract, the project publishes fixes, but patching Larkspur's copy is Larkspur's job alone."

[[check.items.options]]
text = "cost: the free dashboard came without free updates"
why = "The fixed version was free to download on Tuesday. Nothing needed paying for."

[[check.items.options]]
text = "ease of recovery: the dashboard can't be rebuilt quickly"
why = "Nothing broke and nothing needed rebuilding. The fix was simply never installed."

[[check.items]]
label = "Item 2"
question = """Sam has two designs for the new Ballarat depot's scanning server. Both cost the same and run on the same hardware:

- **A**: one server, built by hand from Sam's notes. Rebuilding it after a failure takes about two days.
- **B**: one server, built from an IaC file. After a failure, a fresh one is ready in 20 minutes, then last night's backup is restored.

Which consideration does B win on?"""
hint = "when B's one server fails, does scanning stop?"

[[check.items.options]]
text = "resilience: B keeps scanning when its server fails"
why = "B has one server too, so scanning stops when it fails, until the new one is up."

[[check.items.options]]
text = "availability: B's server goes down less often than A's"
why = "Same hardware, so B fails just as often. Its faster rebuild does shorten each outage, but what B changes is how it recovers."

[[check.items.options]]
text = "compute: B gets more processing power for the money"
why = "Same hardware and the same price: neither has more power."

[[check.items.options]]
text = "ease of recovery: a failed B is back much sooner"
correct = true
why = "Both fail the same way; B is rebuilt from its file in minutes and restored, where A takes two days by hand."
+++
# Technical considerations

## Concept

Before choosing how to build something, weigh its **technical considerations**:

- **Availability**: is it up when people need it? **Resilience**: does it keep working when a part fails? **Ease of recovery**: once it has failed, how fast is it rebuilt and restored?
- **Power** and **compute**: what it needs to run. A battery sensor can't do heavy encryption; a site with unreliable power needs a plan for outages.
- **Usability**: a control people find painful gets worked around.
- **Proprietary vs open source**: anyone can read open-source code, and no one seller can lock you in, but often nobody is under contract to fix it. Proprietary software comes with a vendor's support and patches, but you can't inspect it.
- **Responsibility**: who must patch, support and answer for it. A vendor under contract shares it; with open source and no contract, the project publishes fixes, and installing them is yours.

## Example

A bakery's card terminals ask for the manager's PIN before every refund. At the morning rush she can't keep coming to the counter, so she writes the PIN on a sticky note beside the till. Now anyone can refund.

The control failed on **usability**: people work around what gets in their way.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Responsibility for open-source software with no support contract |
| 2 | Telling ease of recovery from resilience and availability |

Item 1: responsibility is the only right pick: the fix was published on Tuesday, and with no contract nobody but Larkspur would install it. Proprietary vs open source is the tempting trap: readable code isn't why the flaw stayed open, it's how it was fixed in a day; cost fails (the fix was free) and ease of recovery fails (nothing needed rebuilding). Item 2: ease of recovery is the only right pick: both designs have one server and stop when it fails, but B is back in well under an hour, A in two days. Resilience fails (B doesn't keep working through the failure); availability as worded fails (B goes down as often, though its shorter outages do help its uptime); compute fails (same hardware).
