+++
key = "ids-and-ips"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Booking's network IDS reads a copy of all traffic to the three cloud servers. Last month booking moved to HTTPS end to end: the load balancer decrypts each request and encrypts it again to the server, and the IDS reads the traffic between them. Since then the IDS has raised no alerts on web attacks, though a test SQL injection from Tom's laptop reached the servers.

Its logs show the traffic still arrives. What would bring detection back?"""
hint = "what can any device on the wire read once the traffic is encrypted?"

[[check.items.options]]
text = "the vendor's newest signatures for web attacks, loaded on the IDS"
why = "New signatures still have to read the request, and the IDS sees only encrypted bytes."

[[check.items.options]]
text = "the same IDS moved inline as an IPS, so it can block what it finds"
why = "Inline or not, it sees the same encrypted bytes, so it still finds nothing to block."

[[check.items.options]]
text = "a host-based IDS on each server, reading requests after TLS ends"
correct = true
why = "On the server the request has been decrypted, so the host-based IDS reads what the attacker actually sent."

[[check.items.options]]
text = "anomaly detection on the IDS in place of its signature rules"
why = "It could flag odd volumes or timing, but a single SQL injection looks like any other HTTPS request from outside."

[[check.items]]
label = "Item 2"
question = """Each depot's cold-room controllers send the same few readings to one monitoring server every minute, over an old industrial protocol. No IDS vendor has signatures for it, and the controllers run the maker's firmware, which takes no extra software.

Tom wants to know if a controller starts doing anything unusual. Which fits?"""
hint = "with no signatures and no room for an agent, what can still tell a controller's routine from something new?"

[[check.items.options]]
text = "a signature-based network IDS, running the vendor's standard rules"
why = "With no signatures for the protocol, the rules have nothing to match."

[[check.items.options]]
text = "a host-based IDS agent installed on each of the controllers"
why = "The firmware takes no extra software, so there's nowhere to install the agent."

[[check.items.options]]
text = "an inline network IPS, blocking anything its signatures match"
why = "Inline or passive, its signatures still don't know the protocol, so it would match nothing."

[[check.items.options]]
text = "a network IDS on their segment that learns their normal pattern"
correct = true
why = "Anomaly detection fits traffic this regular: it learns the normal pattern and alerts on anything outside it, with no signatures needed."
+++
# Intrusion detection and prevention

## Concept

An **intrusion detection system** (IDS) watches and alerts; an **intrusion prevention system** (IPS) sits inline and can also block (part 2's **Device placement**). Two more choices:

- **where it looks**: a **network** IDS (NIDS) reads traffic on the wire; a **host-based** IDS (HIDS) or IPS (HIPS) runs on one machine and reads its traffic, logs and files. A **wireless** IPS (WIPS) watches the radio, for rogue access points and attacks on Wi-Fi.
- **how it decides**: **signature-based** matches known attack patterns: precise, but blind to anything without a signature. **Anomaly-based** (behaviour or heuristic) learns what's normal and alerts on anything outside it: it can catch the new, but raises more false positives where traffic varies.

Encryption hides a request's content from anything on the wire. Only a system where the traffic is decrypted can read it: the server itself, or a device that decrypts and re-encrypts it.

## Example

A council's wireless IPS raises an alert: a new access point is broadcasting the council's network name from the third floor. Staff find a home router a contractor plugged in under a desk. The WIPS caught a **rogue access point** that no wired monitor would have seen.

## Try it

Read the two questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Two questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Detection after traffic moves to HTTPS |
| 2 | Watching devices with no signatures and no agent |

Item 1: a host-based IDS on each server is the only right pick: it reads requests after TLS ends. New signatures are the tempting trap (they can't read encrypted bytes); moving inline as an IPS sees the same bytes; anomaly detection can't single out one injected request.

Item 2: a network IDS that learns the controllers' normal pattern (anomaly-based) is the only right pick. A signature-based IDS is the tempting trap (no signatures exist); a host-based agent has nowhere to run; an inline IPS still relies on signatures.
