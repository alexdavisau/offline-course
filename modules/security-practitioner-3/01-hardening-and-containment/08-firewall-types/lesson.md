+++
key = "firewall-types"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Booking's search page lets SQL injection through, and the fix in its code is two weeks away. Booking is public, so it must let in HTTPS on port 443 from anywhere.

TLS ends at the cloud provider's load balancer in front of booking's three servers. What keeps the attacks out for those two weeks?"""
hint = "which layer does each option read, and does it see the search request itself?"

[[check.items.options]]
text = "a WAF at the load balancer, checking each request's content"
correct = true
why = "A web application firewall reads each decrypted request at layer 7 and blocks the ones carrying SQL injection, while the code is fixed."

[[check.items.options]]
text = "a layer 4 rule at the load balancer, allowing only port 443"
why = "Port 443 is the one booking needs, and the injected requests arrive on it like every other request."

[[check.items.options]]
text = "the UTM appliance at head office, with its intrusion prevention on"
why = "Booking runs in the cloud, so its traffic never passes through the head-office appliance."

[[check.items.options]]
text = "a rate limit of 100 requests a minute per address"
why = "An injection attempt needs only a few requests at an ordinary pace, so it stays well under any limit real customers can live with."

[[check.items]]
label = "Item 2"
question = """Rosa wants the drivers' laptops kept off gambling and known malware sites, whether they're on depot Wi-Fi, at home or on a phone hotspot.

Office PCs already go through a proxy at head office that filters websites by category. The laptops have no VPN, so away from the office they can't reach it. Which fits?"""
hint = "where is each laptop when the rule needs to work?"

[[check.items.options]]
text = "send the laptops' web traffic through the head-office proxy"
why = "With no VPN, the laptops can reach the proxy only from the office, and Rosa wants filtering at depots, at home and on hotspots too."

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

Each request is well formed, and the client moves to a new cloud address every few hours. Which stops the copying?"""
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

A **rule-based** firewall reads its rules in order: first match wins, and anything unmatched is denied. Firewalls differ by what they read:

- **layer 4**: addresses, ports and session state, quick but blind to content;
- **layer 7**: the request itself. A **web application firewall** (WAF) reads web requests, so it can block injection attacks.

**Unified threat management** (UTM) puts firewall, intrusion prevention, filtering and more in one box, which only guards the traffic that passes through it.

**Rate limiting** caps how often one client may ask, which stops floods and bulk copying made of valid requests.

**Content filtering** blocks website categories, either through a **centralised proxy** (centralized, in the exam's spelling; only for traffic sent through it) or an **agent** on each device (wherever it goes). **Data loss prevention** (DLP) blocks sensitive data on its way out.

## Example

A school puts a UTM box at its office: firewall, intrusion prevention and web filtering in one. Its website runs at a web host in another city.

When the website is attacked, the UTM logs nothing. The attack goes from the internet straight to the host and never passes the office: a **UTM** guards only the traffic that flows through it.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Holding off SQL injection on booking until the code is fixed |
| 2 | Filtering websites on laptops that leave the office |
| 3 | Bulk copying made of valid requests |

Item 1: a WAF at the load balancer is the only right pick: it reads the decrypted request at layer 7. The head-office UTM is the tempting trap (booking's cloud traffic never passes it); a layer 4 rule for port 443 lets the attack in on that port; a rate limit misses an attack that needs only a few requests.

Item 2: a content filter agent on each laptop is the only right pick: it works on any network. The head-office proxy is the tempting trap (with no VPN, only reachable in the office); a DNS block list on depot routers works only at depots; a browser list is fixed and easy to change.

Item 3: rate limiting per API key and address is the only right pick. Blocking the address is the tempting trap (the client moves); a WAF finds nothing wrong in valid requests; a DLP rule on parcel details would stop every real lookup.
