+++
key = "the-quiet-weekend"
work_area = "story"

[check]
type = "answer"
# The way in: vpn-bne, the Brisbane depot's unpatched VPN appliance, in the
# forms people write it: vpn-bne; (the) VPN, VPN appliance, gateway or
# device, with depot's or Brisbane's, unpatched, old or vulnerable, and
# site-to-site in front, and "at the depot" after; the VPN's sign-in flaw
# or firmware; a VPN (firmware) flaw, bug or vulnerability; a (firmware)
# flaw or an exploit in the VPN (appliance) or vpn-bne; unpatched
# firmware on vpn-bne; vpn-bne's firmware; vpn-bne, the depot's VPN
# appliance; through or via any of those. Lead-ins and a reason allowed,
# as in every word answer in this course, and a contrast naming another
# way in ("the VPN, not phishing") or a firmware version after a comma
# ("vpn-bne, firmware 9.1"). Head office's vpn-gw fails, and
# so do what the attackers did once inside (ransomware) and other ways in
# (phishing, RDP, a password spray, the backups).
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((through|via)\s+)?(the\s+|an?\s+)?(vpn-bne(\s*,\s*((the\s+)?(brisbane\s+)?(depot|brisbane)[’']?s?\s+)?((unpatched|old|outdated|vulnerable)\s+)?(site[\s-]to[\s-]site\s+)?vpn(\s+(appliance|gateway|device|box))?)?([’']s)?(\s+(firmware(\s+(flaw|bug|vulnerability|hole))?|flaw|bug|vulnerability|hole|exploit))?|((the\s+)?(brisbane\s+)?(depot|brisbane)[’']?s?\s+)?((unpatched|old|outdated|vulnerable)\s+)?(site[\s-]to[\s-]site\s+)?vpn(\s+(appliance|gateway|device|box))?(\s*,?\s*\(?vpn-bne\)?)?([’']s\s+((sign[\s-]?in|log[\s-]?in|password)\s+(flaw|bug|vulnerability|hole)|firmware(\s+(flaw|bug|vulnerability|hole))?))?(\s+(firmware(\s+(flaw|bug|vulnerability|hole))?|flaw|bug|vulnerability|hole|exploit))?(\s+at\s+the\s+(brisbane\s+)?depot)?|(unpatched|old|outdated)\s+firmware\s+(on|in)\s+(the\s+)?(vpn-bne|((the\s+)?(brisbane\s+)?(depot|brisbane)[’']?s?\s+)?((unpatched|old|outdated|vulnerable)\s+)?(site[\s-]to[\s-]site\s+)?vpn(\s+(appliance|gateway|device|box))?)|((firmware|security)\s+)?(flaw|bug|vulnerability|hole|exploit)\s+in\s+(the\s+)?((brisbane\s+)?(depot|brisbane)[’']?s?\s+)?(vpn-bne|vpn(\s+(appliance|gateway|device|box))?)))((\s*[,;—–]\s*|\s+-+\s*)not\s+((a\s+|an\s+|the\s+)?(phishing(\s+e-?mails?)?|e-?mails?|rdp|remote\s+desktop|password\s+spray(ing)?|stolen\s+passwords?|brute[\s-]?forc(e|ing)|backups?|ransomware|vpn-gw|head\s+office([’']s)?(\s+vpn(-gw)?)?|firewall|sync-bne|malware|an\s+insider|insiders?))(\P{L}.*)?|(\s*,\s*|\s*[—–]\s*|\s+-+\s*)(its\s+)?firmware\s+(version\s+)?v?\d+(\.\d+)*(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "it's what the memory dump pointed at, and what the advisory was about."
+++
# The quiet weekend

## Brief

You're Larkspur Freight's security analyst. It's Saturday 17 October, 7 am, and every time in this story is Sydney time.

Ben Tasker calls from Geelong. Lena Morris, the Brisbane depot's night supervisor, has just rung him: every screen at the Brisbane depot shows the same message. The files are encrypted, and a price is on its way.

The depot opens for Monday's loads in 47 hours. See the incident through.

## Final question

How did the attackers first get in?

## Hint

Look in **What you know** for what the memory dump pointed at, and what the advisory said about it.
