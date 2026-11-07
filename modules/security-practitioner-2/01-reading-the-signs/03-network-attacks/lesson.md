+++
key = "network-attacks"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = """At a depot, Sam finds a small box nobody approved, plugged in behind a printer and passing the office PCs' traffic through itself. On those PCs the booking site opens at an `http://` address with no padlock, though the site has sent every visitor to `https://` for years.

Which attack explains the missing padlock?"""
hint = "being in the middle explains where the attacker is. What took the encryption away?"

[[check.items.options]]
text = "on-path, since the box sits between the PCs and the site"
why = "On-path is where the box sits: it makes the attack possible, but it doesn't explain why the padlock is gone."

[[check.items.options]]
text = "sniffing, since the box can read whatever passes through it"
why = "Sniffing reads what passes, but HTTPS would still be unreadable. Something removed the encryption first."

[[check.items.options]]
text = "DNS cache poisoning, sending the name to a fake address"

[[check.items.options]]
text = "protocol downgrade, keeping every browser on plain HTTP"
correct = true
why = "The box keeps each browser on plain HTTP instead of letting the site move it to HTTPS, so everything can be read: a downgrade."
+++
# Network attacks

## Concept

**On-path** (Security+'s name for man-in-the-middle) is a position: the attacker sits between two parties, often through a **rogue** device, such as an unapproved access point or DHCP server. From there it works:

- **sniffing**: capturing the traffic it can see;
- **spoofing**: faking a source, such as an address or a sender;
- **protocol downgrade**: forcing an older, weaker protocol, such as old TLS, or plain HTTP instead of HTTPS (often called **SSL stripping**), so the traffic can be read.

Sniffing alone can't read encrypted traffic: a downgrade removes the encryption first.

**DNS attacks** target name lookups. In **cache poisoning**, a false answer is planted in a resolver's cache, sending everyone who uses it to the attacker's address until the entry expires.

A **distributed denial of service** (**DDoS**) floods a target from many machines at once.

## Example

A community radio station's volunteers see two Wi-Fi networks called StationNet. The second, broadcast from a car parked outside, has the stronger signal.

That's a **rogue access point**: a way to get **on-path**. What it does from there is a separate question.

## Try it

Read the question, pick an answer, then press **Check**. Press **Reset** to clear your pick.

## Check

One question, four options. Protocol downgrade is the only right pick: the box holds the browsers to plain HTTP, so the padlock is gone and the traffic can be read. On-path is the tempting trap (it's where the box sits, which makes the attack possible, but it doesn't remove encryption). Sniffing fails: on its own it can't read HTTPS. DNS cache poisoning fails: it sends a name to the wrong address, and nothing says the address changed; the box is in the traffic's path.
