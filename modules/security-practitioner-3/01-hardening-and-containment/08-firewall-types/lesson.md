+++
key = "firewall-types"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """The tracking site's search page lets SQL injection through, and the fix in its code is two weeks away. The site is public, so its firewall must let in HTTPS on port 443 from anywhere.

TLS ends at a reverse proxy in front of the site. What keeps the attacks out for those two weeks?"""
hint = "which layer does each option read, and does it see the search request itself?"

[[check.items.options]]
text = "a WAF at the reverse proxy, checking each request's content"
correct = true
why = "A web application firewall reads each decrypted request at layer 7 and blocks the ones carrying SQL injection, while the code is fixed."

[[check.items.options]]
text = "a firewall rule letting in port 443 only from Australian addresses"
why = "The site is still open to any attacker in Australia, or behind an Australian proxy, and the injected requests look the same."

[[check.items.options]]
text = "the UTM appliance at head office, with its intrusion prevention on"
why = "The tracking site runs in the cloud, so its traffic never passes through the head-office appliance."

[[check.items.options]]
text = "a stateful rule that drops packets on 443 outside a session"
why = "Injected requests arrive inside normal sessions; a layer 4 rule sees only addresses, ports and session state."

[[check.items]]
label = "Item 2"
question = """Rosa wants the drivers' laptops kept off gambling and known malware sites, whether they're on depot Wi-Fi, at home or on a phone hotspot.

Office PCs already go through a proxy at head office that filters websites by category."""
hint = "where is each laptop when the rule needs to work?"

[[check.items.options]]
text = "send the laptops through the head-office proxy when they're in the office"
why = "The filter would only apply in the office, and Rosa wants it at depots, at home and on hotspots too."

[[check.items.options]]
text = "a DNS block list on the depot routers, with those categories on it"
why = "It works only on depot Wi-Fi; at home or on a hotspot the laptop uses another DNS server."

[[check.items.options]]
text = "a content filter agent on each laptop, enforcing those categories"
correct = true
why = "Agent-based filtering travels with the laptop, so the categories apply on any network."

[[check.items.options]]
text = "a list of blocked sites in each laptop's browser settings"
why = "A fixed list doesn't keep up with new malware sites, and a driver can change the browser's settings."

[[check.items]]
label = "Item 3"
question = """One client is calling the parcel-tracking API 40,000 times an hour, stepping through parcel numbers one by one to copy the whole list. Real customers make a few calls each.

Each request is well formed, and the client moves to a new cloud address every few hours."""
hint = "what's wrong is how many requests, not what's in each one."

[[check.items.options]]
text = "block the client's current address in the cloud network's firewall"
why = "It moves to a new address every few hours, so the block works only until then."

[[check.items.options]]
text = "rate limiting on tracking lookups, per API key and per address"
correct = true
why = "A cap far above a real customer's few calls stops the bulk copying, whichever address the client moves to, while customers carry on."

[[check.items.options]]
text = "a WAF rule set for SQL injection and cross-site scripting"
why = "Each request is well formed, so those rules have nothing to catch."

[[check.items.options]]
text = "a DLP rule blocking responses that hold any parcel's details"
why = "Every real lookup returns a parcel's details, so it would stop the service for everyone."
+++
# Firewalls and filters

## Concept

A firewall's rules are read in order, first match wins, and anything unmatched is denied. Firewalls differ by what they read:

- **layer 4**: addresses, ports and session state, quick but blind to content;
- **layer 7**: the request itself. A **web application firewall** (WAF) reads web requests, so it can block injection attacks.

**Unified threat management** (UTM) puts firewall, intrusion prevention, filtering and more in one box, which only guards the traffic that passes through it.

**Rate limiting** caps how often one client may ask, which stops floods and bulk copying made of valid requests.

**Content filtering** blocks website categories, either through a **centralised proxy** (only for traffic sent through it) or an **agent** on each device (wherever it goes). **Data loss prevention** (DLP) blocks sensitive data on its way out.

## Example

A café's firewall has two rules for its guest Wi-Fi:

```
1  allow  guest -> any   any port
2  deny   guest -> till  any port
```

A guest's laptop can reach the till: rule 1 matches first, so rule 2 is never read. Swapped, the deny comes first and the till is walled off, while guests still reach the internet.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Holding off SQL injection until the code is fixed |
| 2 | Filtering websites on laptops that leave the office |
| 3 | Bulk copying made of valid requests |

Item 1: a WAF at the reverse proxy is the only right pick: it reads the decrypted request at layer 7. The head-office UTM is the tempting trap (cloud traffic never passes it); an Australian-only rule leaves the site open; a stateful rule sees only layer 4.

Item 2: a content filter agent on each laptop is the only right pick: it works on any network. The head-office proxy is the tempting trap (only in the office); a DNS block list on depot routers works only at depots; a browser list is fixed and easy to change.

Item 3: rate limiting per API key and address is the only right pick. Blocking the address is the tempting trap (the client moves); a WAF finds nothing wrong in valid requests; a DLP rule on parcel details would stop every real lookup.
