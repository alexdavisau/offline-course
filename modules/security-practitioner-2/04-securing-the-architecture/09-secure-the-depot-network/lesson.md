+++
key = "secure-the-depot-network"
work_area = "answer"
project = true
builds_on = ["device-placement", "zero-trust-architecture", "tunnels", "secure-management-and-transfer", "security-service-edge", "failure-modes", "shadowed-rules"]

[check]
type = "answers"

[[check.items]]
label = "The rule that can never match (its number)"
match = "number"
expected = "9"
hint = "for each rule, look only at the rules above it: is every connection it names already caught?"

[[check.items]]
label = "Where the switch management ports should go"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((on|onto|to|into|in)\s+(the\s+|a\s+|an\s+)?)?(out[\s-]*of[\s-]*band(\s+(management|admin|access))?(\s+(network|lan|port|ports|path|console|connection))?|oob(\s+(management|network|management\s+network))?|(separate|dedicated|isolated|independent|physically\s+separate|its\s+own|their\s+own)\s+(physical\s+)?(management|admin|out[\s-]*of[\s-]*band)\s+(network|lan|switch|switches|path)|(separate|dedicated|isolated|independent|physically\s+separate|its\s+own|their\s+own)\s+network(\s+for\s+(management|admin|managing\s+(them|the\s+switches)))?|(management|admin)\s+network|(a\s+)?console\s+server|console\s+ports?(\s+on\s+a\s+separate\s+network)?))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "VLAN 50 is a setting on the same switches. What would still work when those switches are flooded?"

[[check.items]]
label = "The cold-room IPS's failure mode"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((it|the\s+ips|the\s+cold[\s-]room\s+ips)\s+(should\s+)?)?(fail(s|ing)?[\s-]*open(\s+mode)?|open(\s+mode)?|set\s+to\s+fail[\s-]*open))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "if the IPS stops, what stops with it, and what else still guards the segment?"

[[check.items]]
label = "The SSE part for the drivers' access"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((the\s+)?(sse|security\s+service\s+edge)[’']s\s+)?(ztna|zero[\s-]+trust\s+network\s+access)(\s*[,(]?\s*(part\s+of|in|within|from|inside)\s+(the\s+|an\s+|its\s+)?(sse|security\s+service\s+edge)(\s+service)?\)?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "one app, from phones on the road, never the network: which part of SSE does that?"

[[check.items]]
label = "A protocol to replace the supplier's FTP"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((either\s+)?(sftp(\s+over\s+ssh)?|ftps(\s+over\s+tls)?|ssh\s+file\s+transfer(\s+protocol)?|ftp\s+(over|with)\s+(tls|ssl)|(sftp|ftps)\s*(or|and|/)\s*(sftp|ftps)))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "the supplier can do SSH or TLS. Which file transfer protocol rides on either?"

[[check.items]]
label = "The signal that refused Joy's tablet"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((the|her|joy[’']s)\s+)?((device|tablet|endpoint)([’']s)?\s+(health|posture|state|status|compliance|patch\s+level|patch\s+status|update\s+status|health\s+(check|status|signal))|device[\s-]+health|health|(health|posture|state)\s+of\s+(the\s+|her\s+|joy[’']s\s+)?(device|tablet|endpoint)|(missing\s+)?(updates|patches)(\s+missing)?|patch(ing)?\s+(level|status)|(being\s+)?(un)?patched|out[\s-]+of[\s-]+date(\s+(software|updates))?|whether\s+(the|her)\s+(device|tablet)\s+(is|was)\s+(healthy|patched|up[\s-]+to[\s-]+date)))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "her sign-in passed and the tablet is on the inventory. What was left to fail?"

[[check.items]]
label = "Stretch: the weakness two firewall makers guard against"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((a|one|the)\s+)?(single|one|common|shared|same)\s+(flaw|vulnerability|bug|weakness|exploit|zero[\s-]+day)(\s+(in|across|affecting|opening|hitting|shared\s+by|beating|getting\s+through)\s+[^,;:.]*)?|((a|one|the)\s+)?(vendor|maker|manufacturer|firmware)([’']s)?(\s+(specific|wide))?\s+(flaw|vulnerability|bug|weakness)(\s+(in|across|affecting|opening|hitting|shared\s+by)\s+[^,;:.]*)?|((a|one|the)\s+)?(flaw|vulnerability|bug|weakness)\s+(in|shared\s+by|common\s+to|affecting)\s+(one|a\s+single|the\s+same|both|every)\s+[^,;:.]*)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "remember the firmware flaw that let attackers through for nine days. What would one maker for both layers have meant?"
optional = true
+++
# Project: secure the depot network

## Concept

This is the chapter's project. There's no new idea in it. The Brisbane depot, one of Larkspur's five, is being refitted, and Sam has redrafted its network. Once it's right it becomes the model for the other four. Tom wants your review first.

## Example

One line from a library's network design, and one box of its review:

> Sensor: an IDS sensor on the main switch's mirror port, emailing the librarian.

| Box | Answer |
|---|---|
| What the sensor can do about an attack | alert, not block |

It sees a copy of the traffic, so it can tell someone but can't stop anything. Read each line of the design for where things sit, what they can reach, and what happens when they fail.

## Try it

Sam's draft, as of 3 November:

```
BRISBANE REFIT: NETWORK (draft 3)
Switches  managed by SSH from the
          office, on VLAN 50: same
          switches and cables as
          everyone else
Cold room controllers on their own
          segment behind the jump
          host; an inline IPS on
          the segment's one link.
          They keep the rooms cold
          by themselves, but their
          temperature alarms reach
          the duty phone only
          through that link
Firewalls edge and inner, from two
          different makers
Drivers   need the booking app from
          their phones, nothing else;
          today the VPN puts each
          phone on the network
Supplier  sends manifests by FTP;
          its system can also do
          SSH or TLS
Access    Joy's tablet was refused
          on Monday: right password,
          MFA approved, on the
          inventory, three months
          of updates missing
```

The depot's firewall, read top to bottom, first match wins:

```
 # From    To        Port Action
 1 any     any       23   deny
 2 office  jump      22   allow
 3 jump    cold      any  allow
 4 any     cold      any  deny
 5 guest   office    any  deny
 6 office  files     445  allow
 7 office  any       443  allow
 8 guest   internet  443  allow
 9 office  cold      443  allow
10 cold    alerts    443  allow
11 office  printers  9100 allow
12 any     any       any  deny
```

**office** is the staff PCs, **guest** the guest Wi-Fi, **jump** the jump host and **cold** the cold-room controllers' segment. files and printers are servers, and alerts is the service that rings the duty phone: none of them is in office or guest. **internet** is everything outside Larkspur, and **any** covers every zone, device and port.

Fill in the boxes:

1. the rule that can never match a connection (its number on its own, a whole number);
2. where the switches' management ports should go instead;
3. the failure mode the cold-room IPS should have, putting safety first;
4. the part of SSE that should give the drivers the booking app (the part, not the whole service);
5. a protocol to replace the supplier's FTP (one is enough);
6. the signal that refused Joy's tablet.

**Stretch goal:** having the edge and inner firewalls from two different makers guards against one kind of weakness. Which? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the rules, look only above each one. For the cold room, ask what the controllers' link carries, and what is still in place if the IPS stops.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each word answer may have a lead-in (it's, the, a) and a short reason after it (after punctuation, or after a word such as because, since or not):

- the rule: 9, as a number (9, nine): rule 4 already denies every connection to the cold-room segment, so an office PC on 443 to cold is decided there and rule 9 is never read (rule 7 covers it too, but rule 4 comes first). 4 and 7 (the rules that cover it) fail; 3 fails (it overlaps rule 1, but the jump host on any port other than 23 matches it); 10 fails (it's from the segment, not to it, so it matches the alarms); 8, 11 and 12 fail; "rule 9" isn't read as a number;
- the switch management: out-of-band (also out of band, OOB, out-of-band management or network, a separate or dedicated management network, the management network, a separate network, a console server); a VLAN, a management VLAN, a separate VLAN, in-band, SSH and a jump server fail: each still shares the users' switches and cables, as VLAN 50 does now;
- the failure mode: fail-open (also fail open, fails open, open, open mode, it should fail open): the controllers keep the rooms cold by themselves, but their alarms reach the duty phone only through the IPS's link, so a stopped link means nobody hears a failing cold room and the medicines spoil; the jump host and the firewall rules still guard the segment while it's uninspected. Fail-closed, closed and fail-secure fail; so does fail-safe, the word for a lock that opens so people can get out. At the internet edge fail-closed is still right, as **Failure modes** shows;
- the drivers' access: ZTNA (also zero trust network access, ZTNA as part of SSE, the SSE's ZTNA); SSE and SASE fail (the box asks for the part, not the service), and so do a VPN, a remote-access VPN, a CASB, a secure web gateway and zero trust on its own;
- the protocol: SFTP or FTPS (also both, SFTP over SSH, FTPS over TLS, SSH file transfer protocol, FTP over TLS): the supplier can do SSH or TLS, so either works. FTP, FTP through a VPN, TLS, HTTPS, SSH, SCP and "secure FTP" (which names neither) fail;
- the signal: device health (also the device's or tablet's health, device posture, health, missing updates, the patch level, unpatched, out of date): her sign-in passed and the tablet is on the inventory, so its health, three months of updates missing, is what failed. Device inventory, a bare "the device" (the inventory is a device signal too, and it passed), password, MFA, location, user authentication and application access control fail;
- stretch: a single flaw (also one flaw, a single or shared vulnerability, a common or shared flaw, the same flaw, one bug, a maker's, vendor or firmware flaw, a flaw in one maker's firmware, a single zero-day): with two makers, one firmware flaw can't open both layers. Attacks, hackers, malware, a single point of failure, vendor lock-in and a bare "a flaw" fail.

It draws on: Device placement; Zero trust architecture; Tunnels; Secure management and transfer; Security service edge; Failure modes; and Shadowed rules.
