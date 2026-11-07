+++
key = "prioritise-vulnerabilities"
work_area = "answer"

[check]
type = "answer"
# The finding's id: VULN-0193, with or without VULN and its hyphen, 193
# without the leading zero; lead-ins ("it's", "the finding", "fix", "Sam
# should fix") and a reason
# allowed, as in every name answer in this course ("VULN-0193, because
# attackers already use it", "VULN-0193 (the booking API)", "VULN-0193 first
# since it's internet-facing"). Another finding fails, and so does any
# answer that also names another finding's id anywhere after it: a word in
# the text after the id may not be 0204, 204, 0211, 211, 0186 or 186.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((sam\s+should\s+)?fix\s+)?((the\s+)?(finding|id|vulnerability|vuln|one)\s+)?(vuln[\s-]?0?193|0?193)([’']s)?(\s+(finding|one|first|vulnerability))?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|the|booking|api|exploited|internet|attackers|fix|first|cvss|8|not|unlike|then|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|$)|\s*\(|\s+(because|since|with|on|is|first|fixed|goes|comes|as)\b)(?:(?:[\p{L}0-9]{1,2}|[\p{L}0-9]{5,}|[\p{L}0-9--[12]][\p{L}0-9]{2}|1[\p{L}0-9--[8]][\p{L}0-9]|18[\p{L}0-9--[6]]|2[\p{L}0-9--[01]][\p{L}0-9]|20[\p{L}0-9--[4]]|21[\p{L}0-9--[1]]|[\p{L}0-9--[0]][\p{L}0-9]{3}|0[\p{L}0-9--[12]][\p{L}0-9]{2}|01[\p{L}0-9--[8]][\p{L}0-9]|018[\p{L}0-9--[6]]|02[\p{L}0-9--[01]][\p{L}0-9]|020[\p{L}0-9--[4]]|021[\p{L}0-9--[1]])(?:[^\p{L}0-9]|$)|[^\p{L}0-9])*)?'''
match = "regex"
hint = "the highest score isn't the whole story. Which finding are attackers already using, on a system the internet can reach?"
+++
# Prioritising vulnerabilities

## Concept

A CVSS base score describes the flaw, not your situation. To decide what to fix first, ask four more questions:

- **Is it being exploited?** A flaw attackers already use, shown on a government list of **known exploited vulnerabilities** or in your threat feeds, jumps the queue.
- **Is it exposed?** Reachable from the internet beats reachable only from inside, or only by someone already signed in.
- **How much does the asset matter?** A system holding payments or customer data matters more than a test machine.
- **Does something already block it?** A **compensating control**, such as a firewall rule that stops the attack, buys time.

So a 7.5 that attackers are using on a public server can come before a 9.6 on a machine nothing can reach. That's **prioritisation**: the risk in your own setting, not the score alone.

## Example

A dental practice has two findings:

```
id    cvss  exploited  internet
D-11  9.4   no         no
D-12  7.2   yes        yes
```

D-11 is on a spare reception PC kept unplugged in a cupboard. D-12 is the patient booking portal, and attackers are already using the flaw. **D-12** goes first, despite the lower score.

## Try it

Sam's scanner has four open findings:

```
id         cvss  exploited  internet
VULN-0193  8.1   yes        yes
VULN-0204  9.8   no         no
VULN-0211  9.1   no         yes
VULN-0186  7.8   yes        no
```

His notes:

- `VULN-0193`: the booking API, which takes customers' bookings and card payments.
- `VULN-0204`: a test box on its own network, holding no real data and wiped every week.
- `VULN-0211`: the public tracking site. Last week Sam added a firewall rule that blocks this flaw's attack.
- `VULN-0186`: a dock office PC. The attacker must already be signed in to it.

Which finding should Sam fix first? Type its id, then press **Check**. Press **Reset** to clear your answer.

## Hint

The 9.8 is on a box nothing can reach, and the 9.1 is already blocked. Of the two that attackers are using, which can they reach from the internet?

## Check

The answer must be VULN-0193 (also accepted, ignoring capitals: vuln 0193, 0193, 193, lead-ins such as It's VULN-0193, the finding VULN-0193 or Sam should fix VULN-0193 first, and the id followed by a reason, such as VULN-0193, because attackers already use it on the booking API, or VULN-0193 (internet-facing)). VULN-0204 fails: the highest score, but on an isolated test box with no real data. VULN-0211 fails: internet-facing and critical, but a compensating control already blocks it and nobody is known to exploit it. VULN-0186 fails: exploited, but only by someone already signed in to one PC. Any answer that also names another finding's id fails, even in its reason.
