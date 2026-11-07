+++
key = "on-prem-ot-air-gap"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin's audit questionnaire asks: "Is the network that controls the cold rooms air-gapped?"

The cold-room controllers sit on a segment of their own. The only way in is one jump host, which staff reach from the office network and which records every session. The controllers themselves can't reach the internet.

How should you answer?"""
hint = "can any packet travel from an office PC to a controller, by any route?"

[[check.items.options]]
text = "yes: the controllers can't reach the internet themselves"
why = "Air-gapped means no network path at all. There is one: office network, jump host, controllers."

[[check.items.options]]
text = "yes: one monitored way in is as good as an air gap"
why = "A monitored way in is still a way in. It's a good control, but it's segmentation."

[[check.items.options]]
text = "no: OT can't be air-gapped, as its makers need remote access"
why = "Plenty of OT is cut off completely; whether this network is depends on its connections, and it has one."

[[check.items.options]]
text = "no: it's segmented, and the jump host is a way in"
correct = true
why = "A segment reachable through a jump host is segmented, not air-gapped: there's a network path, however well watched."

[[check.items]]
label = "Item 2"
question = """The Geelong depot's fire panel is wired only to its alarms and sprinklers: it has no network port and no radio. Once a year the maker's technician plugs a laptop into its service port to update it.

Geelong's office PCs are on the depot network, and its cold-room controllers are on their segment.

What's the likeliest way malware could reach the fire panel?"""
hint = "the panel has no network at all. What does reach it, and how often?"

[[check.items.options]]
text = "the technician's laptop, on its yearly visit"
correct = true
why = "An air gap is crossed by what people carry over it. The laptop has been on other networks, and it plugs straight in."

[[check.items.options]]
text = "the depot's Wi-Fi, since the panel sits within its range"
why = "The panel has no radio, so a wireless network nearby can't reach it."

[[check.items.options]]
text = "the jump host, the same way in as the cold rooms"
why = "The jump host leads to the cold-room segment. The panel isn't on any network."

[[check.items.options]]
text = "a phishing email opened on one of Geelong's office PCs"
why = "The office PCs have no path to the panel; malware there would still need something to carry it across."
+++
# On-premises, OT and air gaps

## Concept

**On-premises** infrastructure sits in your own buildings: you own the hardware, power, cooling and every patch, and you decide exactly who can reach it.

**OT** (operational technology) runs physical things: refrigeration, conveyors, doors, alarms. Its priorities aren't office IT's: **safety** and **availability** come first, because stopping a controller can spoil stock or hurt someone. So OT runs for decades, often on old software, and is patched rarely, in planned shutdowns, if at all.

An **air-gapped** network has no connection to anything else: no cable, no wireless, no remote access. A segment that's reachable through a jump host or a firewall rule isn't air-gapped; it's segmented.

Gaps are crossed by what people carry over them: a USB stick, a maintenance laptop, an update file. So guard the crossing: scan media on a separate station, check update hashes and record every connection.

## Example

A local council's pool plant room has a controller that doses chlorine. Its maker publishes a security patch. Office IT would install a patch like that tonight, but installing it stops the dosing for 40 minutes.

So the plant team waits for the monthly shutdown and keeps the controller's network locked down until then. **Safety and availability come first** in OT, and patches wait for a planned stop.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Telling an air gap from a segment with a jump host |
| 2 | How an air gap is crossed |

Item 1: no, it's segmented, is the only right pick: the jump host is a network path from the office to the controllers, however well it's watched. "Can't reach the internet" and "one monitored way in" are the tempting traps: both describe good segmentation, not a gap. OT can be air-gapped, so the last option fails. Item 2: the technician's laptop is the only right pick: the panel has no network or radio, so only something plugged into it can carry malware. The Wi-Fi, the jump host and a phishing email all need a network path the panel doesn't have.
