+++
key = "endpoint-and-nac"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Contractors at the depots sometimes plug their own laptops into the network ports, and staff laptops come back from holidays weeks behind on updates.

Tom wants only Larkspur's laptops on the staff network, and only once they're patched with antivirus running. Any other device should land on a separate network that reaches only the update servers. Which meets Tom's aim?"""
hint = "which option checks both whose laptop it is and what state it's in, and acts on the answer?"

[[check.items.options]]
text = "802.1X on every switch port, accepting only Larkspur's laptop certificates"
why = "It keeps contractors' laptops off, but lets a Larkspur laptop in however far behind on updates it is."

[[check.items.options]]
text = "enrol every Larkspur laptop in mobile device management"
why = "MDM manages the laptops enrolled in it; it doesn't stop an unknown laptop plugged into a port."

[[check.items.options]]
text = "a captive portal on the staff network that asks for a staff sign-in"
why = "A staff member's unpatched laptop, or their personal one, signs in and joins like any other."

[[check.items.options]]
text = "network access control: 802.1X plus a health check before joining"
correct = true
why = "NAC checks who the device is (802.1X) and its health (patches, antivirus), and puts anything that fails on the quarantine network to update."

[[check.items]]
label = "Item 2"
question = """Overnight, three alerts fired in three separate consoles: the mail gateway delivered a phishing email to Joy at 23:10, Joy's account signed in from overseas at 23:40, and her laptop started an unknown process at 00:05.

Each went to a different person's queue. Nobody linked them until 09:00, when Joy mentioned the email. What would have linked them?"""
hint = "the three signals came from three different places. What sees all of them at once?"

[[check.items.options]]
text = "antivirus with the latest signatures on every laptop and server"
why = "It sees only files on each machine, and a new process with no signature gets past it."

[[check.items.options]]
text = "XDR, joining laptop, mail and sign-in alerts into one incident"
correct = true
why = "Extended detection and response collects endpoint, mail and identity signals and links them, so one incident shows the email, the sign-in and the process together."

[[check.items.options]]
text = "EDR on every server too, so endpoint alerts cover the whole estate"
why = "More endpoints, but still only endpoints: the mail and sign-in alerts stay in their own consoles."

[[check.items.options]]
text = "MDM on every laptop, so a suspect one can be wiped from afar"
why = "It helps respond once someone knows, but doesn't link the three alerts so that someone knows sooner."
+++
# Endpoints and network access

## Concept

Protecting the devices themselves:

- **antivirus** (AV) blocks files that match known malware;
- **endpoint detection and response** (EDR) records what runs on each device, spots suspicious behaviour, and can isolate the device;
- **extended detection and response** (XDR) joins endpoint signals with network, mail and identity ones, and links them into one incident;
- **mobile device management** (MDM) sets policy, pushes updates, and can lock or wipe enrolled devices.

Deciding which devices join the network is **network access control** (NAC). It can check:

- **who**: **802.1X** makes a device prove its identity, often with a certificate, before its port or Wi-Fi opens;
- **health** (**posture**, or compliance): patches, antivirus, disk encryption, through an installed agent or a temporary one.

A device that fails lands on a **quarantine** network. A **captive portal** is a sign-in page before access, common for guests.

## Example

A university library's Wi-Fi opens a **captive portal**: visitors type an email address and accept the terms, then browse. The portal knows nothing about the laptop, so it's for guests only; the staff network uses something stronger.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Letting only patched Larkspur laptops on |
| 2 | Linking alerts from three separate consoles |

Item 1: NAC (802.1X plus a health check, with quarantine) is the only right pick. 802.1X alone is the tempting trap (it knows whose laptop, not its state); MDM doesn't guard the ports; a captive portal checks only the person.

Item 2: XDR, joining endpoint, mail and identity signals, is the only right pick. EDR on servers too is the tempting trap (still endpoints only); antivirus misses a new process; MDM responds but doesn't link alerts.
