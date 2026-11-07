+++
key = "failure-modes"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Tom is setting up the new IPS that sits inline between the internet and the DMZ, where the tracking site's web server lives. Last month it dropped about 40 injection attempts a day, and one attacker sent malformed packets that looked meant to crash it. A spare unit can be swapped in within 30 minutes. The edge firewall allows port 443 to the web server, and the injection attempts all came in on 443.

Which failure mode should Tom choose, and why?"""
hint = "if the IPS goes down, what does each mode give the attacker who tried to crash it?"

[[check.items.options]]
text = "fail-open: customers keep tracking parcels while it's swapped"
why = "Customers would, and so would 40 injection attempts a day, straight to the server. And an attacker who can crash the IPS opens the door."

[[check.items.options]]
text = "fail-open: the edge firewall still blocks the attacks behind it"
why = "The firewall allows 443 to the web server, and the attacks come in on 443: it would let them all through."

[[check.items.options]]
text = "fail-closed: half an hour offline beats unchecked attacks"
correct = true
why = "Tracking parcels can wait 30 minutes. Uninspected traffic to the server, possibly on an attacker's schedule, can't."

[[check.items.options]]
text = "fail-safe: the tracking site must never be stopped"
why = "Fail-safe is the word for a lock that opens so people can get out. And keeping the site up at any cost is the wrong call here."

[[check.items]]
label = "Item 2"
question = """The cold room at the Sydney depot has one door, with a badge lock. Staff work inside it for up to an hour at a time, sometimes alone. Hollin asks that if the power fails, the door stays locked, to protect the medicines inside.

Which setting should the door's lock have?"""
hint = "what matters more than the medicines when the power fails with someone inside?"

[[check.items.options]]
text = "fail-secure, as Hollin asks: it protects the medicines"
why = "A locked door with the only exit behind it could trap someone in a cold room. People come first."

[[check.items.options]]
text = "fail-closed, so nothing gets past it while the power is off"
why = "Fail-closed is the network word for the same idea as fail-secure: stay shut. It would keep people in, too."

[[check.items.options]]
text = "fail-open on the lock's network link, with the lock unchanged"
why = "The link isn't the danger: the lock itself would still hold the door shut when the power fails."

[[check.items.options]]
text = "fail-safe, so that whoever is inside can always get out"
correct = true
why = "Life safety first: the lock opens when its power fails. The medicines need other protection, such as the building's own locks and alarms."
+++
# Failure modes

## Concept

Any inline device fails sometimes: a crash, a power cut, a full disk. Its **failure mode** is what happens to the traffic then:

- **fail-open**: traffic keeps flowing, uninspected. Nothing stops, but nothing is checked.
- **fail-closed** (also called fail-secure): traffic stops until it's fixed. Nothing gets through unchecked, and nothing gets through at all.

Choose by asking what each costs. In front of a server attackers are targeting, an outage is a nuisance, and an attacker who can crash the device mustn't get an open door: fail-closed. Where stopped traffic puts people or goods in danger, such as a link carrying safety alarms, fail-open, and rely on the controls around it.

Locks use their own words. **Fail-safe** unlocks when the power fails, so people can get out; **fail-secure** stays locked, protecting what's inside. **Life safety comes first**: a door people must be able to leave by is fail-safe.

## Example

A library's IPS in front of its catalogue search is set to fail-open. The catalogue holds nothing private and draws no attacks, and a day without it would stop every loan. When the IPS crashed one Saturday, borrowers kept searching, and the firewall still let in only the web port.

For that device, **fail-open** was the right trade.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Choosing a failure mode for an IPS at the internet edge |
| 2 | Choosing a door lock's setting when people can be inside |

Item 1: fail-closed is the only right pick: half an hour offline is a nuisance, but uninspected injection attempts, possibly after an attacker crashed the IPS on purpose, are not. Fail-open because the firewall still blocks is the tempting trap (it allows 443, which the attacks use); fail-open for customers gives the attackers the same open door; fail-safe is a lock's word. Item 2: fail-safe is the only right pick: life safety first, so the lock opens when the power fails. Fail-secure, as Hollin asks, is the tempting trap (it could trap someone inside); fail-closed is the network word for the same thing; the network link isn't what holds the door.
