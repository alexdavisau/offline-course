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
# (their addresses); a word is a run of letters and digits. Nor may a
# reason start by describing another listed host, as in a list ("dock-pc-07,
# the VPN appliance", "(the public website)"): "the" straight after the
# separator or bracket may not be followed by vpn, appliance, gateway, site,
# website, web, relay, email or tracking, nor by public (or public-facing)
# and then one of those ("the public website", "the public-facing website",
# "the public tracking site"); "the public-facing RDP one" is fine. A contrast later in
# a reason ("unlike the VPN") is fine.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(host|hostname|host\s+name|name|pc|machine|computer|workstation|server|address)\s+|the\s+)?(dock[\s-]?pc[\s-]?0?7(\.larkspur-freight\.example)?|192\.0\.2\.47)([’']s)?(\s+(host|pc|machine|computer|workstation|server|one|box|rdp|remote\s+desktop))?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|open|exposed|password|internet|rdp|remote|port|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|the\s+(?:(?:[a-z0-9]|[a-z0-9]{10,}|[a-z0-9--[123g]][a-z0-9]|1[a-z0-9--[0]]|2[a-z0-9--[5]]|3[a-z0-9--[0]]|g[a-z0-9--[w]]|[a-z0-9--[vw]][a-z0-9]{2}|v[a-z0-9--[p]][a-z0-9]|vp[a-z0-9--[n]]|w[a-z0-9--[ew]][a-z0-9]|we[a-z0-9--[b]]|ww[a-z0-9--[w]]|[a-z0-9--[ms]][a-z0-9]{3}|m[a-z0-9--[a]][a-z0-9]{2}|ma[a-z0-9--[i]][a-z0-9]|mai[a-z0-9--[l]]|s[a-z0-9--[i]][a-z0-9]{2}|si[a-z0-9--[t]][a-z0-9]|sit[a-z0-9--[e]]|[a-z0-9--[erv]][a-z0-9]{4}|e[a-z0-9--[m]][a-z0-9]{3}|em[a-z0-9--[a]][a-z0-9]{2}|ema[a-z0-9--[i]][a-z0-9]|emai[a-z0-9--[l]]|r[a-z0-9--[e]][a-z0-9]{3}|re[a-z0-9--[l]][a-z0-9]{2}|rel[a-z0-9--[a]][a-z0-9]|rela[a-z0-9--[y]]|v[a-z0-9--[p]][a-z0-9]{3}|vp[a-z0-9--[n]][a-z0-9]{2}|vpn[a-z0-9--[g]][a-z0-9]|vpng[a-z0-9--[w]]|[a-z0-9--[p]][a-z0-9]{5}|p[a-z0-9--[u]][a-z0-9]{4}|pu[a-z0-9--[b]][a-z0-9]{3}|pub[a-z0-9--[l]][a-z0-9]{2}|publ[a-z0-9--[i]][a-z0-9]|publi[a-z0-9--[c]]|[a-z0-9--[gw]][a-z0-9]{6}|g[a-z0-9--[a]][a-z0-9]{5}|ga[a-z0-9--[t]][a-z0-9]{4}|gat[a-z0-9--[e]][a-z0-9]{3}|gate[a-z0-9--[w]][a-z0-9]{2}|gatew[a-z0-9--[a]][a-z0-9]|gatewa[a-z0-9--[y]]|w[a-z0-9--[e]][a-z0-9]{5}|we[a-z0-9--[b]][a-z0-9]{4}|web[a-z0-9--[s]][a-z0-9]{3}|webs[a-z0-9--[i]][a-z0-9]{2}|websi[a-z0-9--[t]][a-z0-9]|websit[a-z0-9--[e]]|[a-z0-9--[t]][a-z0-9]{7}|t[a-z0-9--[r]][a-z0-9]{6}|tr[a-z0-9--[a]][a-z0-9]{5}|tra[a-z0-9--[c]][a-z0-9]{4}|trac[a-z0-9--[k]][a-z0-9]{3}|track[a-z0-9--[i]][a-z0-9]{2}|tracki[a-z0-9--[n]][a-z0-9]|trackin[a-z0-9--[g]]|[a-z0-9--[a]][a-z0-9]{8}|a[a-z0-9--[p]][a-z0-9]{7}|ap[a-z0-9--[p]][a-z0-9]{6}|app[a-z0-9--[l]][a-z0-9]{5}|appl[a-z0-9--[i]][a-z0-9]{4}|appli[a-z0-9--[a]][a-z0-9]{3}|applia[a-z0-9--[n]][a-z0-9]{2}|applian[a-z0-9--[c]][a-z0-9]|applianc[a-z0-9--[e]])(?:[^a-z0-9]|$)|public(?:[^a-z0-9]*facing)?(?:[^a-z0-9]+(?:[a-z0-9]|[a-z0-9]{10,}|[a-z0-9--[123g]][a-z0-9]|1[a-z0-9--[0]]|2[a-z0-9--[5]]|3[a-z0-9--[0]]|g[a-z0-9--[w]]|[a-z0-9--[vw]][a-z0-9]{2}|v[a-z0-9--[p]][a-z0-9]|vp[a-z0-9--[n]]|w[a-z0-9--[ew]][a-z0-9]|we[a-z0-9--[b]]|ww[a-z0-9--[w]]|[a-z0-9--[ms]][a-z0-9]{3}|m[a-z0-9--[a]][a-z0-9]{2}|ma[a-z0-9--[i]][a-z0-9]|mai[a-z0-9--[l]]|s[a-z0-9--[i]][a-z0-9]{2}|si[a-z0-9--[t]][a-z0-9]|sit[a-z0-9--[e]]|[a-z0-9--[erv]][a-z0-9]{4}|e[a-z0-9--[m]][a-z0-9]{3}|em[a-z0-9--[a]][a-z0-9]{2}|ema[a-z0-9--[i]][a-z0-9]|emai[a-z0-9--[l]]|r[a-z0-9--[e]][a-z0-9]{3}|re[a-z0-9--[l]][a-z0-9]{2}|rel[a-z0-9--[a]][a-z0-9]|rela[a-z0-9--[y]]|v[a-z0-9--[p]][a-z0-9]{3}|vp[a-z0-9--[n]][a-z0-9]{2}|vpn[a-z0-9--[g]][a-z0-9]|vpng[a-z0-9--[w]]|[a-z0-9--[f]][a-z0-9]{5}|f[a-z0-9--[a]][a-z0-9]{4}|fa[a-z0-9--[c]][a-z0-9]{3}|fac[a-z0-9--[i]][a-z0-9]{2}|faci[a-z0-9--[n]][a-z0-9]|facin[a-z0-9--[g]]|[a-z0-9--[gw]][a-z0-9]{6}|g[a-z0-9--[a]][a-z0-9]{5}|ga[a-z0-9--[t]][a-z0-9]{4}|gat[a-z0-9--[e]][a-z0-9]{3}|gate[a-z0-9--[w]][a-z0-9]{2}|gatew[a-z0-9--[a]][a-z0-9]|gatewa[a-z0-9--[y]]|w[a-z0-9--[e]][a-z0-9]{5}|we[a-z0-9--[b]][a-z0-9]{4}|web[a-z0-9--[s]][a-z0-9]{3}|webs[a-z0-9--[i]][a-z0-9]{2}|websi[a-z0-9--[t]][a-z0-9]|websit[a-z0-9--[e]]|[a-z0-9--[t]][a-z0-9]{7}|t[a-z0-9--[r]][a-z0-9]{6}|tr[a-z0-9--[a]][a-z0-9]{5}|tra[a-z0-9--[c]][a-z0-9]{4}|trac[a-z0-9--[k]][a-z0-9]{3}|track[a-z0-9--[i]][a-z0-9]{2}|tracki[a-z0-9--[n]][a-z0-9]|trackin[a-z0-9--[g]]|[a-z0-9--[a]][a-z0-9]{8}|a[a-z0-9--[p]][a-z0-9]{7}|ap[a-z0-9--[p]][a-z0-9]{6}|app[a-z0-9--[l]][a-z0-9]{5}|appl[a-z0-9--[i]][a-z0-9]{4}|appli[a-z0-9--[a]][a-z0-9]{3}|applia[a-z0-9--[n]][a-z0-9]{2}|applian[a-z0-9--[c]][a-z0-9]|applianc[a-z0-9--[e]])(?:[^a-z0-9]|$)|[^a-z0-9]*$))|$)|\s*\(\s*(the\s+(?:(?:[a-z0-9]|[a-z0-9]{10,}|[a-z0-9--[123g]][a-z0-9]|1[a-z0-9--[0]]|2[a-z0-9--[5]]|3[a-z0-9--[0]]|g[a-z0-9--[w]]|[a-z0-9--[vw]][a-z0-9]{2}|v[a-z0-9--[p]][a-z0-9]|vp[a-z0-9--[n]]|w[a-z0-9--[ew]][a-z0-9]|we[a-z0-9--[b]]|ww[a-z0-9--[w]]|[a-z0-9--[ms]][a-z0-9]{3}|m[a-z0-9--[a]][a-z0-9]{2}|ma[a-z0-9--[i]][a-z0-9]|mai[a-z0-9--[l]]|s[a-z0-9--[i]][a-z0-9]{2}|si[a-z0-9--[t]][a-z0-9]|sit[a-z0-9--[e]]|[a-z0-9--[erv]][a-z0-9]{4}|e[a-z0-9--[m]][a-z0-9]{3}|em[a-z0-9--[a]][a-z0-9]{2}|ema[a-z0-9--[i]][a-z0-9]|emai[a-z0-9--[l]]|r[a-z0-9--[e]][a-z0-9]{3}|re[a-z0-9--[l]][a-z0-9]{2}|rel[a-z0-9--[a]][a-z0-9]|rela[a-z0-9--[y]]|v[a-z0-9--[p]][a-z0-9]{3}|vp[a-z0-9--[n]][a-z0-9]{2}|vpn[a-z0-9--[g]][a-z0-9]|vpng[a-z0-9--[w]]|[a-z0-9--[p]][a-z0-9]{5}|p[a-z0-9--[u]][a-z0-9]{4}|pu[a-z0-9--[b]][a-z0-9]{3}|pub[a-z0-9--[l]][a-z0-9]{2}|publ[a-z0-9--[i]][a-z0-9]|publi[a-z0-9--[c]]|[a-z0-9--[gw]][a-z0-9]{6}|g[a-z0-9--[a]][a-z0-9]{5}|ga[a-z0-9--[t]][a-z0-9]{4}|gat[a-z0-9--[e]][a-z0-9]{3}|gate[a-z0-9--[w]][a-z0-9]{2}|gatew[a-z0-9--[a]][a-z0-9]|gatewa[a-z0-9--[y]]|w[a-z0-9--[e]][a-z0-9]{5}|we[a-z0-9--[b]][a-z0-9]{4}|web[a-z0-9--[s]][a-z0-9]{3}|webs[a-z0-9--[i]][a-z0-9]{2}|websi[a-z0-9--[t]][a-z0-9]|websit[a-z0-9--[e]]|[a-z0-9--[t]][a-z0-9]{7}|t[a-z0-9--[r]][a-z0-9]{6}|tr[a-z0-9--[a]][a-z0-9]{5}|tra[a-z0-9--[c]][a-z0-9]{4}|trac[a-z0-9--[k]][a-z0-9]{3}|track[a-z0-9--[i]][a-z0-9]{2}|tracki[a-z0-9--[n]][a-z0-9]|trackin[a-z0-9--[g]]|[a-z0-9--[a]][a-z0-9]{8}|a[a-z0-9--[p]][a-z0-9]{7}|ap[a-z0-9--[p]][a-z0-9]{6}|app[a-z0-9--[l]][a-z0-9]{5}|appl[a-z0-9--[i]][a-z0-9]{4}|appli[a-z0-9--[a]][a-z0-9]{3}|applia[a-z0-9--[n]][a-z0-9]{2}|applian[a-z0-9--[c]][a-z0-9]|applianc[a-z0-9--[e]])(?:[^a-z0-9]|$)|public(?:[^a-z0-9]*facing)?(?:[^a-z0-9]+(?:[a-z0-9]|[a-z0-9]{10,}|[a-z0-9--[123g]][a-z0-9]|1[a-z0-9--[0]]|2[a-z0-9--[5]]|3[a-z0-9--[0]]|g[a-z0-9--[w]]|[a-z0-9--[vw]][a-z0-9]{2}|v[a-z0-9--[p]][a-z0-9]|vp[a-z0-9--[n]]|w[a-z0-9--[ew]][a-z0-9]|we[a-z0-9--[b]]|ww[a-z0-9--[w]]|[a-z0-9--[ms]][a-z0-9]{3}|m[a-z0-9--[a]][a-z0-9]{2}|ma[a-z0-9--[i]][a-z0-9]|mai[a-z0-9--[l]]|s[a-z0-9--[i]][a-z0-9]{2}|si[a-z0-9--[t]][a-z0-9]|sit[a-z0-9--[e]]|[a-z0-9--[erv]][a-z0-9]{4}|e[a-z0-9--[m]][a-z0-9]{3}|em[a-z0-9--[a]][a-z0-9]{2}|ema[a-z0-9--[i]][a-z0-9]|emai[a-z0-9--[l]]|r[a-z0-9--[e]][a-z0-9]{3}|re[a-z0-9--[l]][a-z0-9]{2}|rel[a-z0-9--[a]][a-z0-9]|rela[a-z0-9--[y]]|v[a-z0-9--[p]][a-z0-9]{3}|vp[a-z0-9--[n]][a-z0-9]{2}|vpn[a-z0-9--[g]][a-z0-9]|vpng[a-z0-9--[w]]|[a-z0-9--[f]][a-z0-9]{5}|f[a-z0-9--[a]][a-z0-9]{4}|fa[a-z0-9--[c]][a-z0-9]{3}|fac[a-z0-9--[i]][a-z0-9]{2}|faci[a-z0-9--[n]][a-z0-9]|facin[a-z0-9--[g]]|[a-z0-9--[gw]][a-z0-9]{6}|g[a-z0-9--[a]][a-z0-9]{5}|ga[a-z0-9--[t]][a-z0-9]{4}|gat[a-z0-9--[e]][a-z0-9]{3}|gate[a-z0-9--[w]][a-z0-9]{2}|gatew[a-z0-9--[a]][a-z0-9]|gatewa[a-z0-9--[y]]|w[a-z0-9--[e]][a-z0-9]{5}|we[a-z0-9--[b]][a-z0-9]{4}|web[a-z0-9--[s]][a-z0-9]{3}|webs[a-z0-9--[i]][a-z0-9]{2}|websi[a-z0-9--[t]][a-z0-9]|websit[a-z0-9--[e]]|[a-z0-9--[t]][a-z0-9]{7}|t[a-z0-9--[r]][a-z0-9]{6}|tr[a-z0-9--[a]][a-z0-9]{5}|tra[a-z0-9--[c]][a-z0-9]{4}|trac[a-z0-9--[k]][a-z0-9]{3}|track[a-z0-9--[i]][a-z0-9]{2}|tracki[a-z0-9--[n]][a-z0-9]|trackin[a-z0-9--[g]]|[a-z0-9--[a]][a-z0-9]{8}|a[a-z0-9--[p]][a-z0-9]{7}|ap[a-z0-9--[p]][a-z0-9]{6}|app[a-z0-9--[l]][a-z0-9]{5}|appl[a-z0-9--[i]][a-z0-9]{4}|appli[a-z0-9--[a]][a-z0-9]{3}|applia[a-z0-9--[n]][a-z0-9]{2}|applian[a-z0-9--[c]][a-z0-9]|applianc[a-z0-9--[e]])(?:[^a-z0-9]|$)|[^a-z0-9]*$))|[^t\s]|t[^h]|th[^e]|the[^\s]|$)|\s+(because|since|with|on|running|exposing|has|is)\b|\s+(rdp|3389|remote\s+desktop)\b|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b)(?:(?:[\p{L}0-9]|[\p{L}0-9]{6,}|[\p{L}0-9--[123g]][\p{L}0-9]|1[\p{L}0-9--[0]]|2[\p{L}0-9--[5]]|3[\p{L}0-9--[0]]|g[\p{L}0-9--[w]]|[\p{L}0-9--[w]][\p{L}0-9]{2}|w[\p{L}0-9--[w]][\p{L}0-9]|ww[\p{L}0-9--[w]]|[\p{L}0-9--[m]][\p{L}0-9]{3}|m[\p{L}0-9--[a]][\p{L}0-9]{2}|ma[\p{L}0-9--[i]][\p{L}0-9]|mai[\p{L}0-9--[l]]|[\p{L}0-9--[v]][\p{L}0-9]{4}|v[\p{L}0-9--[p]][\p{L}0-9]{3}|vp[\p{L}0-9--[n]][\p{L}0-9]{2}|vpn[\p{L}0-9--[g]][\p{L}0-9]|vpng[\p{L}0-9--[w]])(?:[^\p{L}0-9]|$)|[^\p{L}0-9])*)?'''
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

- `www`: the public website, patched monthly.
- `mail`: receives Larkspur's email, so it must be reachable.
- `vpn-gw`: the VPN appliance, updated to the maker's latest release last week; sign-in needs MFA.
- `dock-pc-07`: a dock office PC. Someone forwarded port 3389 to it so a supervisor could work from home. Password only.

Which host is the riskiest exposure? Type its host name, then press **Check**. Press **Reset** to clear your answer.

## Hint

A VPN appliance is a real target, but this one is patched and asks for MFA. Look for the machine that was never meant to face the internet.

## Check

The answer must be dock-pc-07 (also accepted, ignoring capitals: dock pc 07, its full name dock-pc-07.larkspur-freight.example, its address 192.0.2.47, lead-ins such as It's dock-pc-07 or the PC dock-pc-07, and the name followed by a reason, such as dock-pc-07, because RDP is open to the internet, dock-pc-07 with RDP on 3389, or dock-pc-07 is the riskiest). vpn-gw fails: VPN appliances are prized targets, but this one is built to face the internet, patched last week and behind MFA. www and mail fail: they're meant to be reachable. RDP or 3389 alone fails (the question asks for the host), and so does any answer that also names another listed host, by name or address, even in its reason, or lists one by description (dock-pc-07, the VPN appliance).
