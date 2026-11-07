+++
key = "device-placement"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last month's injection attempts against the tracking site all reached its web server in the DMZ. Tom only read about them in the next morning's report.

He wants the next ones dropped before they get to the server, without changing the app. The edge firewall has to keep allowing port 443 to the web server, because customers use it.

Where should the new device go?"""
hint = "for each option, ask whether the attack's own packets have to pass through it."

[[check.items.options]]
text = "an IDS sensor on the DMZ switch's mirror port, alerting at once"
why = "A mirror port gets a copy of the traffic. The sensor can raise the alarm sooner, but the attack still reaches the server."

[[check.items.options]]
text = "a proxy in the office zone, inspecting every request staff make"
why = "A proxy in the office sees what staff send out. Customers' requests to the tracking site never pass it."

[[check.items.options]]
text = "a jump server in the DMZ, as the one way in to the web server"
why = "A jump server is the way in for admins. Customers still have to reach the site on port 443."

[[check.items.options]]
text = "an IPS, placed inline between the edge firewall and the DMZ"
correct = true
why = "Every request to the DMZ passes through it, so it can drop an attack before it arrives: prevention needs to be inline."

[[check.items]]
label = "Item 2"
question = """Larkspur's edge firewall and the firewall between the office and the server zone come from different makers. Sam proposes replacing the inner one with a second unit from the edge firewall's maker: one console, one set of training, and 20% off.

Last year a flaw in that maker's firmware let attackers straight through its firewalls for nine days, until a fix came out.

What would Sam's change cost Larkspur?"""
hint = "think back to those nine days. With Sam's change, what would the inner firewall have done?"

[[check.items.options]]
text = "attack surface: two units of one make would expose more ports"
why = "The same two firewalls, with the same ports open. Nothing new can be reached."

[[check.items.options]]
text = "diversity: one firmware flaw would open both layers at once"
correct = true
why = "With two makers, a flaw in one still leaves the other standing. With one maker, the flaw that gets past the edge gets past the inner firewall too."

[[check.items.options]]
text = "little: the edge has to fail before the inner one matters"
why = "That's exactly the case to plan for: with one maker, the flaw that beats the edge beats the inner firewall as well."

[[check.items.options]]
text = "security zones: the office and server zone would merge"
why = "The inner firewall still sits between them, with the same rules: the zones stay."
+++
# Device placement

## Concept

A **security zone** is a group of systems with the same level of trust and the same rules: the internet, the DMZ, the office. Controls sit on the boundaries between zones, and where a device is placed decides what it can do:

- an **IPS** (intrusion prevention system) sits **inline**: traffic passes through it, so it can drop an attack;
- an **IDS** (intrusion detection system) sensor is **passive**: it watches a copy of the traffic from a tap or a switch's mirror port, so it can alert but never block;
- a **proxy** sits between users and what they request, inspecting the requests;
- a **jump server** is the one hardened way for admins into a sensitive zone.

The **attack surface** is everything an attacker could reach: each exposed service adds to it. **Diversity** means building layers from different makers or technologies, so one flaw doesn't open them all.

## Example

A library puts an IDS sensor on its switch's mirror port. One night someone sends the catalogue server a known attack. The sensor spots it within a second and emails the librarian, and the attack reaches the server anyway.

The sensor did its job, which is to **alert**. It sees a copy, so stopping an attack takes a device the traffic itself passes through.

## Try it

Read both questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Placing a device that has to stop attacks, not just see them |
| 2 | What replacing two makers of firewall with one gives up |

Item 1: an IPS inline between the edge firewall and the DMZ is the only right pick: only a device the requests pass through can drop them. The IDS sensor on a mirror port is the tempting trap (it sees a copy, so it alerts but can't block); a proxy in the office never sees customers' requests; a jump server is for admins, and customers must still reach the site. Item 2: diversity is the only right pick: with one maker, a single firmware flaw opens both layers. "Little" is the tempting trap (the edge failing is exactly the case the inner layer is for); the attack surface and the zones don't change.
