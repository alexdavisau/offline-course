+++
key = "people-places-and-signals"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """At the Sydney depot, a man in a courier's vest walks through the badge-only cold-room door right behind Ben, who has his hands full and doesn't look back. The man photographs the delivery schedule on the wall and leaves.

Which control would have stopped him getting in?"""
hint = "what would have kept the door from letting two people through on one sign-in?"

[[check.items.options]]
text = "CCTV covering the cold-room door"
why = "A camera records who went in. It doesn't stop anyone: it's detective, not preventive."

[[check.items.options]]
text = "an access vestibule at the cold-room door"
correct = true
why = "With two doors, the inner one opening only after the outer one closes behind one person, nobody can follow Ben in on his badge."

[[check.items.options]]
text = "replacing the badges with harder-to-clone cards"
why = "The man never used a badge, so a better one changes nothing. He walked in on Ben's."

[[check.items.options]]
text = "a PIN pad as well as the badge reader"
why = "A PIN guards Ben's badge, not the door behind him: the man walked in on Ben's sign-in."
+++
# People, places and signals

## Concept

**Human** vectors: **impersonation**; **contractors** and **visitors**, on site with some trust; the **watering hole**, a website a target group often visits, where attackers plant malware and wait; and **biometric spoofing**, a copied fingerprint or face fooling a reader.

**Physical** vectors: **lock and key** (picked locks, copied keys) and **access passes**. An **access vestibule** is a small room with two doors: the second opens only once the first has closed behind one person, which stops tailgating.

**IoT** devices (cameras, sensors, printers) and **OT** (operational technology, running physical processes) are often weak routes in.

**Signal** vectors: **Bluetooth**, other **RF** (radio) and **NFC**, the short-range radio in badges. A simple badge tells any reader its number, so one held close can copy it (**cloning**). In an **NFC relay**, a reader beside a victim's badge passes its replies, live, to an accomplice at the door, so the door talks to the real badge.

## Example

A council's planners often read a local planning forum. Attackers plant malware on the forum, and three planners' PCs are infected in the same week. No email was sent to anyone.

The attackers waited where their targets go: a **watering hole**.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. The access vestibule is the only right pick: it lets one person through at a time, so nobody can follow a badge holder in. CCTV is the tempting trap (it records the man; it doesn't stop him). A PIN pad is the other trap (stronger sign-in, but the man never signed in: he walked in on Ben's). Harder-to-clone badges fail for the same reason.
