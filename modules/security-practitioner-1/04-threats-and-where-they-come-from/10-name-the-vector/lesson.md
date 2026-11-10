+++
key = "name-the-vector"
work_area = "answer"
project = true
builds_on = ["threat-actors-in-depth", "motivations", "apt", "message-and-image-vectors", "attachment-and-browser-vectors", "network-and-remote-vectors", "supply-chain-and-endpoint-vectors", "people-places-and-signals"]

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Drivers at the Melbourne depot find notices on their windscreens: "Unpaid parking at this site. Scan to pay within 24 hours or your car will be towed." The code opens a page asking for a card number and their Larkspur login.

Which vector delivered the attack?"""
hint = "nobody was sent a message. How did the address reach their phones?"

[[check.items.options]]
text = "smishing: the page opens on their phones"
why = "No text message was sent. The phone only opened what the printed code pointed to."

[[check.items.options]]
text = "a watering hole: a site all drivers visit"

[[check.items.options]]
text = "a QR code on a printed notice"
correct = true
why = "The notice's QR code hid the address until it was scanned: an image-based vector, delivered on paper."

[[check.items.options]]
text = "embedded content in an email"

[[check.items]]
label = "Item 2"
question = """Lucia gets a message in Larkspur's workplace chat from "Accounts Payable, Coastline", marked External. It has a "shared invoice" link that asks her to sign in.

Which vector is it?"""
hint = "where did the message actually arrive?"

[[check.items.options]]
text = "a message in a collaboration tool"
correct = true
why = "It arrived in the workplace chat from an outside account, where it can pass for an internal message. No email was involved."

[[check.items.options]]
text = "email phishing: it's an invoice request"
why = "Invoices usually come by email, which is the trap. This one came through the workplace chat."

[[check.items.options]]
text = "RCS: it arrived as a chat message"

[[check.items.options]]
text = "a malicious attachment"

[[check.items]]
label = "Item 3"
question = """A USB stick labelled "Payroll 2026" lies in the depot car park. Nadia plugs it into her PC to find its owner. It shows up as a keyboard and, within seconds, types PowerShell commands that open a connection to 203.0.113.50.

Which vector is it?"""
hint = "PowerShell is what ran once the attack was in. What brought it in?"

[[check.items.options]]
text = "living off the land: it ran PowerShell"
why = "PowerShell was the tool used once inside. The route in was the stick pretending to be a keyboard."

[[check.items.options]]
text = "an accidental insider: Nadia plugged it in"
why = "That names an actor, not a route. Nadia was the target, and the route was the device she plugged in."

[[check.items.options]]
text = "a VNC session opened from outside"

[[check.items.options]]
text = "external media: a malicious USB device"
correct = true
why = "The stick was the route in: external media that posed as a keyboard and typed the attacker's commands."

[[check.items]]
label = "Item 4"
question = """Kenji installs a free "PDF Merge Pro" add-on from his browser's store to combine delivery dockets. Weeks later, payroll's session cookies are being sent from his browser to 198.51.100.23. No PDF came by email.

Which vector is it?"""
hint = "the PDFs are a cover story. What could read his payroll session?"

[[check.items.options]]
text = "a PDF file carrying a malicious script"
why = "No PDF carried code. The add-on could read every page Kenji opened, payroll's session cookies included."

[[check.items.options]]
text = "a malicious browser extension"
correct = true
why = "An extension can read every page Kenji opens. This one posed as a PDF tool and sent his session cookies out."

[[check.items.options]]
text = "a breach of the browser's maker"

[[check.items.options]]
text = "a fake CAPTCHA asking him to paste a command"

[[check.items]]
label = "Item 5"
question = """A contractor, hired for one day to fix the dock doors, plugs his own laptop into a spare network socket to download a manual. The laptop is infected, and within the hour it's scanning Larkspur's internal network.

Which vector is it?"""
hint = "he's here for one day and runs none of Larkspur's IT. How did the infected laptop reach that socket?"

[[check.items.options]]
text = "a human vector, through someone on site"
correct = true
why = "A visiting contractor connected an unmanaged, infected laptop inside the network: a human vector and an untrusted endpoint."

[[check.items.options]]
text = "supply chain, through a managed service provider"
why = "An MSP runs your IT with standing access. This contractor fixes doors for a day and runs none of Larkspur's IT."

[[check.items.options]]
text = "a malicious USB device"

[[check.items.options]]
text = "remote desktop open to the internet"

[[check.items]]
label = "Item 6"
question = """Ben installs the latest firmware for the handheld scanners from the scanner maker's own update site, as he does every quarter. The file is properly signed with the maker's key. Attackers had broken into the maker's build system and added a backdoor before it was signed.

Which vector is it?"""
hint = "the update site served exactly what the maker built. Where was the backdoor added?"

[[check.items.options]]
text = "supply chain, through a managed service provider"
why = "The scanner maker sells products; it doesn't run Larkspur's IT. The supplier here is a vendor."

[[check.items.options]]
text = "a watering hole: the maker's update site"
why = "A watering hole plants malware on a site to catch its visitors. Here the product itself was poisoned before the maker signed it."

[[check.items.options]]
text = "a phishing link to a fake update site"

[[check.items.options]]
text = "supply chain, through the maker's update"
correct = true
why = "The backdoor was added at the supplier, before signing, so a trusted, properly signed update carried it in."

[[check.items]]
label = "Item 7"
question = """In the first month of the Hollin contract, before the cold-room controllers had a network segment of their own, their maker set up remote support on the controller PC at the Brisbane depot, and asked for a firewall rule to reach it. One night that month the cold room was set to 15 °C. The VPN's logs showed no sign-in that night; the firewall logged a connection from 203.0.113.9 to port 5900 on 192.0.2.61, allowed by the rule the maker asked for.

Which vector is it?"""
hint = "follow the port in the firewall's log."

[[check.items.options]]
text = "a flaw in the VPN appliance"
why = "The VPN shows no sign-in that night, and the connection went to port 5900, VNC's port, not to the VPN."

[[check.items.options]]
text = "supply chain, through a vendor's update"
why = "No update was involved. The maker left a remote-access service open, and the attacker came in through it."

[[check.items.options]]
text = "VNC remote access open to the internet"
correct = true
why = "Port 5900 is VNC's, and the maker's rule let an outside address reach it straight from the internet: a whole desktop for anyone who finds it."

[[check.items.options]]
text = "a Bluetooth link from the car park"

[[check.items]]
label = "Item 8"
question = """The badge log shows Joy's badge opening the Sydney depot's server-room door at 2.14 am on Sunday. Joy was at home asleep, her badge in her bag. On Friday, a stranger stood very close behind her in a coffee queue for several minutes. The badges are simple cards that give the same number to any reader.

Which vector is it?"""
hint = "a relay needs the real badge at the moment the door opens. Where was Joy's at 2.14 am?"

[[check.items.options]]
text = "an NFC relay, passing her badge's replies live"
why = "A relay needs Joy's badge beside an attacker's reader as the door opens. At 2.14 am it was in her bag at home."

[[check.items.options]]
text = "her badge was cloned over NFC in the queue"
correct = true
why = "A simple card gives its number to any reader, so a reader held close in the queue could copy it. The copy opened the door on Sunday."

[[check.items.options]]
text = "tailgating behind someone with a badge"
why = "The log shows Joy's badge itself opening the door, not someone following a badge holder."

[[check.items.options]]
text = "spoofing the door's fingerprint reader"

[[check.items]]
label = "Stretch: item 9"
question = """A dispatcher who was fired last month still has a working login. He copies Margaret's private emails and posts them on a public forum under the banner "Larkspur Workers' Voice", "so everyone can see what she's really like". He asks for nothing.

Pick the threat actor and the motivation."""
hint = "one answer is who he is; the other is why he did it to one person."
optional = true

[[check.items.options]]
text = "hacktivist"
why = "The banner borrows a cause, but he used access Larkspur gave him to hit one manager, and the cause asks for nothing to change."

[[check.items.options]]
text = "insider"
correct = true
why = "He used access Larkspur gave him and never closed: an insider, even though he has left."

[[check.items.options]]
text = "revenge"
correct = true
why = "He's getting back at one person who he feels wronged him, and asks for nothing."

[[check.items.options]]
text = "notoriety"
why = "Posting in public isn't the same as wanting fame. He aims to embarrass Margaret, not to be known himself."

[[check.items.options]]
text = "competitor"
+++
# Project: name the vector

## Concept

This is the chapter's project. There's no new idea in it. Tom has collected eight incidents from Larkspur's first year with Hollin Pharma, and wants each one's route in named for the risk register. A ninth, the stretch, asks who was behind one and why.

## Example

One incident from a community radio station, worked through:

A presenter gets a text: "Your parcel is held. Pay $2.99 here." The link opens a fake courier page.

The route in was a text message, so it's **SMS** (smishing). It isn't a watering hole: nobody went looking for the page.

## Try it

Pick one answer for each of items 1 to 8. The stretch item asks for two; it's optional, and the project passes without it. Each item gives two routes that both look plausible, so read the details: they decide. Press **Check** as often as you like; each item ticks off on its own. Press **Reset** to clear your answers.

## Hint

Ask what the attack came in through, not what it did once it was in, and not who was fooled.

## Check

Eight required one-answer items and one "Choose 2" stretch, each checked on its own; the correct options are marked in the front matter, each with a line on why. The home lesson each item draws on:

| Item | Home lesson |
|---|---|
| 1 | Message and image vectors |
| 2 | Message and image vectors |
| 3 | Supply chain and endpoint vectors |
| 4 | Attachment and browser vectors |
| 5 | People, places and signals |
| 6 | Supply chain and endpoint vectors |
| 7 | Network and remote access vectors |
| 8 | People, places and signals |
| 9 (stretch) | Threat actors in depth; Motivations |

Each letter a to d is correct for two of the required items. No item repeats a Try it from this chapter.

It draws on: Threat actors in depth; Motivations; Advanced persistent threats; Message and image vectors; Attachment and browser vectors; Network and remote access vectors; Supply chain and endpoint vectors; and People, places and signals.
