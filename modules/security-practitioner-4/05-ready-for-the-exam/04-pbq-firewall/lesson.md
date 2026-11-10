+++
key = "pbq-firewall"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "Rule 1, internet to portal: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s+only)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "who outside needs the portal, and over what?"

[[check.items]]
label = "Rule 2, dispatch to portal: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((deny|denied|block(ed)?|drop(ped)?|reject(ed)?)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(deny|denied|block(ed)?|drop(ped)?|reject(ed)?)(\s+only)?)(\s+from\s+(the\s+)?dispatch(\s+pc)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "dispatch is in the office range, and rule 3 comes after this one. What must rule 2 stop?"

[[check.items]]
label = "Rule 3, office to portal: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((443(\s*/\s*(tcp|udp))?(\s*\(\s*https\s*\)|\s*/\s*https|\s+https)?|https(\s*\(\s*(port\s+)?443\s*\)|\s*/\s*443|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?443)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s+only)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "what do office staff use the portal for?"

[[check.items]]
label = "Rule 4, dispatch to portal: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?(8443)(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?(8443)(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s+only)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the one thing dispatch may reach on the portal."

[[check.items]]
label = "Rule 5, mgmt to portal: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((22(\s*/\s*(tcp|udp))?(\s*\(\s*ssh\s*\)|\s*/\s*ssh|\s+ssh)?|ssh(\s*\(\s*(port\s+)?22\s*\)|\s*/\s*22|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?22)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((22(\s*/\s*(tcp|udp))?(\s*\(\s*ssh\s*\)|\s*/\s*ssh|\s+ssh)?|ssh(\s*\(\s*(port\s+)?22\s*\)|\s*/\s*22|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?22)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s+only)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "how do Sam's admins log in to the portal's server?"

[[check.items]]
label = "Rule 6, portal to dns: action and port"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s*[,:;—–]\s*|\s+-+\s*|\s+)((on|to|for|over)\s+)?((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((53(\s*/\s*(tcp|udp))?(\s*\(\s*dns\s*\)|\s*/\s*dns|\s+dns)?|dns(\s*\(\s*(port\s+)?53\s*\)|\s*/\s*53|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?53)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s+only)?|((tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)(\s*[/:]\s*|\s+))?(port\s+)?((53(\s*/\s*(tcp|udp))?(\s*\(\s*dns\s*\)|\s*/\s*dns|\s+dns)?|dns(\s*\(\s*(port\s+)?53\s*\)|\s*/\s*53|(\s*,\s*|\s+)((on|over)\s+)?((tcp|udp)\s+)?(port\s+)?53)?))(\s*/\s*(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp)|\s+(tcp|udp|tcp/udp|tcp\s+and\s+udp|udp\s+and\s+tcp))?(\s*[,:;—–]\s*|\s+-+\s*|\s+)(allow(ed)?|permit(ted)?|accept(ed)?|pass)(\s+only)?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the portal looks up names. On which port?"
+++
# A firewall PBQ

## Concept

Firewall PBQs give you a short brief and a rule table to fill in. Read it as the firewall does:

- **Top to bottom, first match wins.** A packet takes the first rule that fits it; later rules never see it.
- **Default deny.** The last rule blocks anything no earlier rule allowed, so allow only what the brief asks for.
- A **narrow deny must sit above a wide allow** that would otherwise catch the same traffic (part 2's **Shadowed rules**).
- Each rule is one action and one port. "Any" opens everything, so it's almost never the answer.

Work rule by rule: who is talking to whom, what for, and does an earlier rule already decide it?

## Example

A community radio station's stream server gives listeners audio on port 8000. Everything else to it is blocked.

```
#  From      To      Port  Action
1  internet  stream  8000  allow
2  any       any     any   deny
```

Rule 1 lets listeners in. Rule 2, the default deny, stops the rest.

## Try it

Hollin Pharma's pharmacies will order medicines through a new Larkspur portal. Sam has drafted its firewall. The zones:

```
internet  outside Larkspur
office    10.20.1.0/24
dispatch  10.20.1.15, in office
mgmt      10.20.9.0/24, admins
portal    10.20.5.10
dns       10.20.5.53
```

The brief:

- Pharmacies use the portal's web pages over HTTPS, port 443.
- Office staff use the same pages.
- The dispatch PC must **not** use the pages. It may reach only the portal's order feed, on port 8443.
- Sam's admins log in to the portal's server with SSH, port 22.
- The portal looks names up on Larkspur's DNS server, port 53.

```
#  From      To      Port  Action
1  internet  portal  ?     ?
2  dispatch  portal  ?     ?
3  office    portal  ?     ?
4  dispatch  portal  ?     ?
5  mgmt      portal  ?     ?
6  portal    dns     ?     ?
7  any       any     any   deny
```

For each of rules 1 to 6, type the action and the port in its box, such as `allow 80`, then press **Check**. Press **Reset** to clear your answers.

## Hint

Rule 2 sits above rule 3 for a reason: dispatch's address is inside office's range.

## Check

| Box | Answer | Passes |
|---|---|---|
| Rule 1 | allow 443 | allow 443, permit tcp/443, 443 allow, allow https, allow port 443, allow 443 only, accept 443, allow HTTPS 443, allow 443 (https), permit 443/https, allow https on port 443, allow https (port 443) |
| Rule 2 | deny 443 | deny 443, block 443, drop tcp/443, 443 deny, deny https, reject port 443, deny HTTPS (443), deny 443 from dispatch |
| Rule 3 | allow 443 | as rule 1 |
| Rule 4 | allow 8443 | allow 8443, permit tcp/8443, 8443 allow, allow port 8443 |
| Rule 5 | allow 22 | allow 22, allow ssh, permit tcp/22, 22 allow, allow SSH 22, allow ssh (22), allow ssh on port 22 |
| Rule 6 | allow 53 | allow 53, allow dns, permit udp/53, allow udp 53, allow tcp/udp 53, allow tcp and udp 53, allow DNS (53), allow dns on 53, allow dns over udp 53 |

Each box also passes a reason after because, since or as (the reason isn't marked).

Rule 1: pharmacies come from the internet and need the pages on 443. Rule 2 must **deny 443**: dispatch is inside office, so without it rule 3 would let dispatch use the pages, and first match means rule 2 decides before rule 3 is read. Allow 443 at rule 2 fails: it does the opposite of the brief. Rule 3: office staff need the pages, **allow 443**. Rule 4: dispatch's one need, **allow 8443**; allow 443 here fails, as rule 2 has already denied it. Rule 5: SSH, **allow 22**. Rule 6: DNS, **allow 53**.

In every box, the wrong port fails (80, 8080, 23, 3389, 853), the wrong action fails, "any" fails, a port with no action fails, two ports in one box fail, and so does a service named with the wrong port (allow ssh 443, allow https 8443): each rule is one action and one port.
