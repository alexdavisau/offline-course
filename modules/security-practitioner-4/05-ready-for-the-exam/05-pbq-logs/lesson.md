+++
key = "pbq-logs"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "The attack the directory log shows"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(a\s+|an\s+)?(((vertical|admin(istrator)?)\s+)?privileges?\s+(escalation|elevation)(\s*\(\s*vertical\s*\))?|(escalation|elevation)\s+of\s+privileges?|privesc|vertical\s+escalation)(\s+(by|via|through|using)\s.+|\s*[,;:—–]\s*(by|via|through|using|adding|it\s+added|kb[-_\s]?mreid)\b.*)?((\s*[,;—–]\s*|\s+-+\s*)not\s+((a\s+|an\s+)?(horizontal(\s+privilege)?(\s+escalation)?|lateral\s+movement|account\s+takeover|brute[\s-]?force|credential\s+stuffing|password\s+spray(ing)?|phishing))(\P{L}.*)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "what did the account do to its own rights?"

[[check.items]]
label = "The address the attacker came from"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((from\s+)?(the\s+)?((ip|source)\s+)?(address\s+)?203\.0\.113\.91)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(198\.51\.100\.17|monday[’']?s(\s+(address|one|sign[\s-]?in|login))?))(\P{L}.*)?|\s*,\s*the\s+((tuesday|13\s+oct(ober)?|0?1[:.]12)([’']s)?\s+)?(vpn\s+)?(sign[\s-]?in|log[\s-]?in|login|session|connection)(\P{L}.*)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "one VPN sign-in doesn't look like Kelvin Bay's usual ones. Which?"

[[check.items]]
label = "The account the attacker used"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((kelvin\s+bay['’]s\s+)?(the\s+vendor(['’]s)?\s+account\s+)?(the\s+)?((user|account|vpn\s+account|kelvin\s+bay(['’]s)?\s+account)(\s*,\s*|\s+))?kb[-_\s]?mreid(['’]s(\s+vpn)?\s+account|\s+account)?(\s*\(\s*kelvin\s+bay\s*\))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(swhitlock|ltran))(\P{L}.*)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the same name runs through all three logs."

[[check.items]]
label = "When the account gained admin rights, Larkspur time"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((at\s+)?((2026-10-13|13\s+oct(ober)?(\s+2026)?|oct(ober)?\s+13(th)?(,?\s+2026)?|tuesday(\s+13\s+oct(ober)?)?|tue)(\s*t\s*|\s+at\s+|,\s*|\s+))?0?1[:.]16([:.]45)?(\s*a\.?m\.?)?(\s*\(?\s*\+11(:?00)?\s*\)?|\s+aedt|\s+larkspur\s+time)?(\s+(on\s+)?(2026-10-13|13\s+oct(ober)?(\s+2026)?|oct(ober)?\s+13(th)?(,?\s+2026)?|tuesday(\s+13\s+oct(ober)?)?|tue))?)((\s*[,;—–]\s*|\s+-+\s*)not\s+((the\s+)?(0?1[:.](12|24|25)([:.]\d\d)?|0?9[:.]14([:.]\d\d)?|13[:.]05([:.]\d\d)?|0?7[:.]40([:.]\d\d)?|1[:.]16([:.]\d\d)?\s*p\.?m\.?|(the\s+)?(vpn\s+)?(sign[\s-]?in|log[\s-]?in|login)))(\P{L}.*)?|(\s*[,;—–]\s*|\s+-+\s*)the\s+(dir(ectory)?(\.log)?)\s+(line|entry)(\P{L}.*)?)?((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the directory log, not the VPN or file server log."

[[check.items]]
label = "The FIRST containment step"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((((disabl(e|ing)|lock(ing)?(\s+out)?|suspend(ing)?|deactivat(e|ing)|block(ing)?)\s+((the\s+)?kb[-_\s]?mreid(['’]s)?(\s+(vpn\s+)?account)?|(the\s+|its\s+|their\s+)?(kelvin\s+bay(['’]s)?\s+)?(vpn\s+)?account(\s+kb[-_\s]?mreid)?|(the\s+)?(vendor|user)(\s+account)?(\s+kb[-_\s]?mreid)?|it|them)(\s+out)?)|((end(ing)?|kill(ing)?|terminat(e|ing)|cut(ting)?(\s+off)?|drop(ping)?|clos(e|ing)|disconnect(ing)?|revok(e|ing))\s+(the\s+|its\s+|their\s+|kb[-_\s]?mreid(['’]s)?\s+)?((vpn|active|live|open|current|attacker['’]?s)\s+)*(sessions?|connections?|access)(\s+(of|for|from)\s+kb[-_\s]?mreid)?|disconnect(ing)?\s+(the\s+)?(kb[-_\s]?mreid|account|user|attacker)(\s+from\s+the\s+vpn)?|kick(ing)?\s+(them|it|kb[-_\s]?mreid|the\s+attacker)\s+(off|out)(\s+(of\s+)?the\s+vpn)?))((\s*,\s*|\s+)(and\s+|then\s+|and\s+then\s+)?((((disabl(e|ing)|lock(ing)?(\s+out)?|suspend(ing)?|deactivat(e|ing)|block(ing)?)\s+((the\s+)?kb[-_\s]?mreid(['’]s)?(\s+(vpn\s+)?account)?|(the\s+|its\s+|their\s+)?(kelvin\s+bay(['’]s)?\s+)?(vpn\s+)?account(\s+kb[-_\s]?mreid)?|(the\s+)?(vendor|user)(\s+account)?(\s+kb[-_\s]?mreid)?|it|them)(\s+out)?)|((end(ing)?|kill(ing)?|terminat(e|ing)|cut(ting)?(\s+off)?|drop(ping)?|clos(e|ing)|disconnect(ing)?|revok(e|ing))\s+(the\s+|its\s+|their\s+|kb[-_\s]?mreid(['’]s)?\s+)?((vpn|active|live|open|current|attacker['’]?s)\s+)*(sessions?|connections?|access)(\s+(of|for|from)\s+kb[-_\s]?mreid)?|disconnect(ing)?\s+(the\s+)?(kb[-_\s]?mreid|account|user|attacker)(\s+from\s+the\s+vpn)?|kick(ing)?\s+(them|it|kb[-_\s]?mreid|the\s+attacker)\s+(off|out)(\s+(of\s+)?the\s+vpn)?))|((reset(ting)?|chang(e|ing))\s+(the\s+|its\s+|their\s+|kb[-_\s]?mreid['’]?s\s+)?(vpn\s+)?(password|credentials?)|remov(e|ing)\s+(it|them|kb[-_\s]?mreid)\s+from\s+(the\s+)?it-admins(\s+group)?)))?|((reset(ting)?|chang(e|ing))\s+(the\s+|its\s+|their\s+|kb[-_\s]?mreid['’]?s\s+)?(vpn\s+)?(password|credentials?)|remov(e|ing)\s+(it|them|kb[-_\s]?mreid)\s+from\s+(the\s+)?it-admins(\s+group)?)(\s*,\s*|\s+)(and\s+|then\s+|and\s+then\s+)?(((disabl(e|ing)|lock(ing)?(\s+out)?|suspend(ing)?|deactivat(e|ing)|block(ing)?)\s+((the\s+)?kb[-_\s]?mreid(['’]s)?(\s+(vpn\s+)?account)?|(the\s+|its\s+|their\s+)?(kelvin\s+bay(['’]s)?\s+)?(vpn\s+)?account(\s+kb[-_\s]?mreid)?|(the\s+)?(vendor|user)(\s+account)?(\s+kb[-_\s]?mreid)?|it|them)(\s+out)?)|((end(ing)?|kill(ing)?|terminat(e|ing)|cut(ting)?(\s+off)?|drop(ping)?|clos(e|ing)|disconnect(ing)?|revok(e|ing))\s+(the\s+|its\s+|their\s+|kb[-_\s]?mreid(['’]s)?\s+)?((vpn|active|live|open|current|attacker['’]?s)\s+)*(sessions?|connections?|access)(\s+(of|for|from)\s+kb[-_\s]?mreid)?|disconnect(ing)?\s+(the\s+)?(kb[-_\s]?mreid|account|user|attacker)(\s+from\s+the\s+vpn)?|kick(ing)?\s+(them|it|kb[-_\s]?mreid|the\s+attacker)\s+(off|out)(\s+(of\s+)?the\s+vpn)?)))((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the attacker is still connected. What stops them using the account at all, right now?"
+++
# A log PBQ

## Concept

Log PBQs print a few short logs and ask what happened. Work in this order:

1. **Line up the times.** Check each log's time zone, then read the events as one story.
2. **Find the odd one out.** A new address, an hour nobody works, an account doing what it never does. Some lines are normal traffic left in to mislead: a **decoy** has a ticket, a usual address or a usual hour.
3. **Name it** with the exam's term, from what the lines show, not what you guess.
4. **Pick the step the question asks for.** If it says containment, choose what stops the attacker now: not removing what they left (eradication) or rebuilding (recovery), which come later (**Incident response, phase by phase**).

## Example

A school's log shows a teacher's account signing in at 02:00 from an overseas address, then downloading every class list. The teacher was asleep at home.

The odd line is the 02:00 sign-in. Containment first: **disable the account**, so the downloads stop.

## Try it

Tom has built you a practice PBQ from last month's drill, run during Kelvin Bay's pilot, in which a hired tester played an attacker. Kelvin Bay, Larkspur's pilot monitoring vendor, has one VPN account, `kb-mreid`, for its monitoring server; it has never held admin rights. Read the logs as if it's 07:40 on the drill's Tuesday, 13 October. All times are Larkspur time (+11:00).

```
vpn.log
2026-10-12 13:05:11 login kb-mreid
  from 198.51.100.17
2026-10-12 13:47:40 logout kb-mreid
2026-10-13 01:12:09 login kb-mreid
  from 203.0.113.91
2026-10-13 07:40:02 kb-mreid
  still connected
```

```
dir.log
2026-10-12 09:14:02 swhitlock
  add ltran to drivers
  ticket HD-5512
2026-10-13 01:16:45 kb-mreid
  add kb-mreid to it-admins
```

```
fs.log
2026-10-13 01:24:02 login kb-mreid
  groups: it-admins
2026-10-13 01:25:13 task created
  "sync7" by kb-mreid
```

Type each answer in its box, then press **Check**. Press **Reset** to clear your answers.

## Hint

Monday's lines are the decoys: a ticket, a working afternoon, an address Kelvin Bay uses.

## Check

| Box | Passes |
|---|---|
| Attack | privilege escalation, vertical privilege escalation, escalation of privilege, elevation of privilege, privesc, privilege escalation by adding itself to it-admins |
| Address | 203.0.113.91, from 203.0.113.91, the address 203.0.113.91 |
| Account | kb-mreid, the kb-mreid account, kb-mreid's account, user kb-mreid, Kelvin Bay's account kb-mreid, Kelvin Bay's kb-mreid account, the vendor account kb-mreid |
| Time | 01:16:45, 1:16:45, 01:16, 1:16 am, 2026-10-13T01:16:45, 01:16:45 on 13 October, 01:16:45 +11:00, 01:16:45 Larkspur time |
| Containment | disable the account, disable kb-mreid, disable kb-mreid's account, disable the vendor account, lock kb-mreid out, end its VPN session, kill the session, disconnect kb-mreid from the VPN, kick them off the VPN, revoke its access, both together, and either with a password reset or the removal from it-admins |

Each box also passes a reason after because, since or as (the reason isn't marked). The first four also pass a contrast naming a wrong option, such as "203.0.113.91, not 198.51.100.17".

Attack: `kb-mreid` added **itself** to `it-admins`, an account given rights it was never meant to have: **vertical privilege escalation** (part 2's **Privilege escalation**). Horizontal fails: it went up to admin, not sideways. Lateral movement, account takeover and brute force fail: nothing shows a guessed password or a hop between machines; the directory line is the escalation.

Address: **203.0.113.91**, Tuesday's sign-in at 01:12. 198.51.100.17 fails: Monday's afternoon session, Kelvin Bay's usual address.

Account: **kb-mreid**. `swhitlock` and `ltran` fail: Monday's change has a ticket and touched someone else.

Time: **01:16:45** on Tuesday, in `dir.log`. 01:12 fails (the sign-in), as do 01:24 and 01:25 (using the rights), 09:14 and 13:05 (Monday's decoys) and 1:16 pm.

Containment: the attacker is still connected at 07:40, so **disable the account** or **end its VPN session** first. Removing `kb-mreid` from `it-admins` alone fails: the attacker keeps a live session with Kelvin Bay's access. Resetting the password alone fails: the open session goes on (alongside disabling the account or ending the session, it passes). Blocking 203.0.113.91 fails: the attacker can come back from another address. Isolating the file server leaves the account free elsewhere. Deleting `sync7` is eradication, and restoring or rebuilding the file server is recovery: both come after containment.
