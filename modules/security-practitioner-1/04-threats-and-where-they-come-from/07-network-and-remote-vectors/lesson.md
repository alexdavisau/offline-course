+++
key = "network-and-remote-vectors"
work_area = "answer"

[check]
type = "answer"
# The host's name, dock-pc-07 (also with spaces for the hyphens, the full
# name under larkspur-freight.example, or its address 192.0.2.47); lead-ins
# ("it's", "the host", "the PC") and a reason allowed, as in every name
# answer in this course, including "with RDP open", "on 3389", "is the
# riskiest" and "RDP open to the internet". Another
# host, the service alone (RDP, 3389) or a second host after it fails. The
# text after the name may not name another listed host anywhere: no word
# www, mail or gw (vpn-gw, vpn gw), vpngw, or the numbers 10, 25 or 30
# (their addresses); a word is a run of letters and digits.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|pc|machine|computer|workstation|server|address)\s+|the\s+)?(dock[\s-]?pc[\s-]?0?7(\.larkspur-freight\.example)?|192\.0\.2\.47)([’']s)?(\s+(host|pc|machine|computer|workstation|server|one|box|rdp|remote\s+desktop))?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|the|open|exposed|password|internet|rdp|remote|port|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|$)|\s*\(|\s+(because|since|with|on|running|exposing|has|is)\b|\s+(rdp|3389|remote\s+desktop)\b|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b)(?:(?:[\p{L}0-9]|[\p{L}0-9]{6,}|[\p{L}0-9--[123g]][\p{L}0-9]|1[\p{L}0-9--[0]]|2[\p{L}0-9--[5]]|3[\p{L}0-9--[0]]|g[\p{L}0-9--[w]]|[\p{L}0-9--[w]][\p{L}0-9]{2}|w[\p{L}0-9--[w]][\p{L}0-9]|ww[\p{L}0-9--[w]]|[\p{L}0-9--[m]][\p{L}0-9]{3}|m[\p{L}0-9--[a]][\p{L}0-9]{2}|ma[\p{L}0-9--[i]][\p{L}0-9]|mai[\p{L}0-9--[l]]|[\p{L}0-9--[v]][\p{L}0-9]{4}|v[\p{L}0-9--[p]][\p{L}0-9]{3}|vp[\p{L}0-9--[n]][\p{L}0-9]{2}|vpn[\p{L}0-9--[g]][\p{L}0-9]|vpng[\p{L}0-9--[w]])(?:[^\p{L}0-9]|$)|[^\p{L}0-9])*)?'''
match = "regex"
hint = "a VPN appliance is built to face the internet. Which machine isn't?"
+++
# Network and remote access vectors

## Concept

Some routes in need no message at all, only something listening on the internet:

- **infrastructure devices** such as routers, firewalls and VPN appliances, and **virtualised** ones running as software. They face the internet by design, so an unpatched flaw in one is prized;
- **session keys**: a key or token lifted from a device or from traffic lets an attacker carry on someone else's session;
- **remote access**: **remote desktop** (RDP, port 3389) and **VNC** (port 5900) give a whole desktop. Opened straight to the internet, they meet password guessing and exploits around the clock.

Remote staff should come in through a **VPN** with MFA, then reach desktops from inside.

An exposure is riskier when the service wasn't built to face the internet, its sign-in is weak, or a break-in there reaches a lot.

## Example

A sports club's exposure list:

```
host  port  service
www   443   https
nas   5000  file-share admin
```

The website is meant to be public. The NAS holds members' files and its admin page was never meant for the internet: that's the **exposure to close**.

## Try it

Sam has listed Larkspur's internet-facing hosts:

```
host        address     port  service
www         192.0.2.10  443   https
mail        192.0.2.25  25    smtp
vpn-gw      192.0.2.30  443   vpn
dock-pc-07  192.0.2.47  3389  rdp
```

His notes:

- `www`: the public tracking site, patched monthly.
- `mail`: receives Larkspur's email, so it must be reachable.
- `vpn-gw`: the VPN appliance, updated to the maker's latest release last week; sign-in needs MFA.
- `dock-pc-07`: a dock office PC. Someone forwarded port 3389 to it so a supervisor could work from home. Password only.

Which host is the riskiest exposure? Type its host name, then press **Check**. Press **Reset** to clear your answer.

## Hint

A VPN appliance is a real target, but this one is patched and asks for MFA. Look for the machine that was never meant to face the internet.

## Check

The answer must be dock-pc-07 (also accepted, ignoring capitals: dock pc 07, its full name dock-pc-07.larkspur-freight.example, its address 192.0.2.47, lead-ins such as It's dock-pc-07 or the PC dock-pc-07, and the name followed by a reason, such as dock-pc-07, because RDP is open to the internet, dock-pc-07 with RDP on 3389, or dock-pc-07 is the riskiest). vpn-gw fails: VPN appliances are prized targets, but this one is built to face the internet, patched last week and behind MFA. www and mail fail: they're meant to be reachable. RDP or 3389 alone fails (the question asks for the host), and so does any answer that also names another listed host, by name or address, even in its reason.
