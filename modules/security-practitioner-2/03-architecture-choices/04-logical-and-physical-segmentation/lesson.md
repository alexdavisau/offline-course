+++
key = "logical-and-physical-segmentation"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Hollin's medicine-tracking sensors only report readings. (The cold-room controllers, which set the temperature, keep their own segment and jump host.)

At the Sydney depot, Sam's pilot runs the sensors' cables in a conduit of their own, labelled HOLLIN, to the comms cupboard. There they plug into ports 21 to 24 of the office switch. Sam has set those ports to VLAN 40, and the switch lets only the monitoring server reach VLAN 40.

Rosa's audit form asks what kind of segmentation the sensors have. What's the right answer?"""
hint = "the cables are separate as far as the cupboard. Where do they end, and what keeps their traffic apart there?"

[[check.items.options]]
text = "physical: their cables run apart from everyone else's"
why = "Separate cables end on the office's own switch. What keeps the traffic apart is a switch setting."

[[check.items.options]]
text = "air-gapped: nothing but the monitoring server can reach them"
why = "An allowed connection is still a connection. Air-gapped means none at all."

[[check.items.options]]
text = "logical: the office switch's own settings separate them"
correct = true
why = "They share the office switch, and VLAN 40 and its rule, which are settings, keep them apart: that's logical segmentation."

[[check.items.options]]
text = "none: they plug into the same switch as the office PCs"
why = "Sharing hardware doesn't mean no segmentation: VLAN 40 and its rule do separate them, in configuration."

[[check.items]]
label = "Item 2"
question = """Hollin's auditor reads the answer and adds a requirement for every depot: a wrong port setting, or a flaw in the office switches, must never be able to put an office device on the sensors' network.

The readings must still reach the monitoring server, and through it Hollin's dashboard, every minute.

Which design meets the requirement?"""
hint = "for each design, ask what would have to go wrong for an office device to join: a setting, or a cable?"

[[check.items.options]]
text = "an air gap: no connection to the sensors at all"
why = "The readings must leave every minute. An air gap would stop them."

[[check.items.options]]
text = "sensors on switches of their own, with one firewall link"
correct = true
why = "Nothing joins their switches to the office ones except the firewall port: no setting on the office switches can reach them."

[[check.items.options]]
text = "a second VLAN, with a stricter rule, on the office switches"
why = "Still the office switches: a wrong port setting or a switch flaw there could join the two."

[[check.items.options]]
text = "software-defined networking, so one controller sets every rule"
why = "Rules set from one place are still configuration on shared hardware: one bad rule pushed out reaches everything."
+++
# Logical and physical segmentation

## Concept

Security basics showed segmentation with VLANs. There are two ways to build the walls:

- **Logical segmentation** separates traffic by configuration: VLANs on shared switches, access control lists, or **software-defined networking**, where one controller sets the rules for the whole network. It's cheap and quick to change, but the segments share hardware, so one wrong port setting, or a flaw in a switch, can join them.
- **Physical segmentation** gives a segment its own switches and its own cables. Nothing joins it to the rest except a link added on purpose, such as one firewall port. It costs more and is slower to change, but no setting elsewhere can reach it.

Neither is an air gap: both still connect somewhere. To tell them apart, ask what would have to go wrong for traffic to cross: a setting, or a cable.

## Example

A sports club's cameras have a switch of their own. But that switch's uplink plugs straight into the club's office switch, on an ordinary port, with no firewall between them.

Separate hardware, yet any office PC can reach the cameras. Physical separation counts only while the one link between the segments is controlled. Here it isn't, so in practice **the cameras aren't segmented**.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Telling logical from physical segmentation (separate cables, shared switch) |
| 2 | Choosing the design that a requirement needs |

Item 1: logical is the only right pick: the sensors' cables are separate, but they end on the office switch, and VLAN 40 and its rule, which are settings, keep them apart. Physical is the tempting trap (separate cables aren't enough without separate switches); air-gapped fails because the monitoring server connects; none fails because the VLAN does separate them. Item 2: switches of their own with one firewall link is the only right pick: physical segmentation, which no office setting can undo. An air gap would stop the readings; another VLAN and software-defined networking are both configuration on shared hardware.
