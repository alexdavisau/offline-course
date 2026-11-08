+++
key = "recovery-plan"
work_area = "answer"
project = true
builds_on = ["recovery-sites", "power", "backup-types", "incremental-restore", "mtbf-and-mttr", "availability-maths"]

[check]
type = "answers"

[[check.items]]
label = "The kind of recovery site the targets need"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(hot([\s-]+((recovery|dr|disaster[\s-]+recovery|standby)\s+)?site)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)(((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|\d|running\b|rto\b|up\b|back\b)(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+to\s+(meet|hit|reach|match|achieve)\b.*|\s+for\s+(the|a|an|its|booking|thirty|\d+)\b.*|\s+given\s+(the|a|an|its|\d+)\b.*|\s+at\s+(the\s+melbourne|melbourne|\d+)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "how quickly must booking be running again, and which kind of site is running that soon?"

[[check.items]]
label = "Backup sets to restore after a failure on a Wednesday morning (a whole number)"
match = "number"
expected = "5"
hint = "start at the last full backup and count each incremental the chain needs up to the night before."

[[check.items]]
label = "The booking servers' MTBF (in hours)"
match = "number"
expected = "400"
hint = "add up all three servers' hours before dividing by the failures."

[[check.items]]
label = "The MTTR from the last three repairs (in hours)"
match = "number"
expected = "12"
hint = "add the three repair times, then divide by how many repairs there were."

[[check.items]]
label = "What the 30-day lock protects the backups from"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((ransomware(\s+attacks?)?(\s+(deleting|encrypting|changing|wiping|destroying|overwriting)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?)?|(encryption|deletion|destruction)(\s+(or|and)\s+(encryption|deletion|destruction))*\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?)|(malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|someone|anyone|(rogue|malicious)\s+(admins?|administrators?|staff|insiders?)|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin))\s+(deleting|changing|encrypting|altering|modifying|wiping|overwriting|destroying|tampering\s+with)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?|(being\s+)?(deleted|changed|altered|modified|tampered\s+with|overwritten|wiped|destroyed|erased)(\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))*(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|being\s+encrypted(\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))*(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|encrypted((\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))+(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))|(unauthori[sz]ed\s+|accidental\s+|malicious\s+)?(deletions?|deleting|tampering|modifications?|modifying|alterations?|altering|changes?|changing|overwriting|wiping|destruction|destroying|erasure|erasing)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?)((\s*,\s*(and\s+|or\s+)?|\s+(and|or|&)\s+|\s*/\s*)((ransomware(\s+attacks?)?(\s+(deleting|encrypting|changing|wiping|destroying|overwriting)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?)?|(encryption|deletion|destruction)(\s+(or|and)\s+(encryption|deletion|destruction))*\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?)|(malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|someone|anyone|(rogue|malicious)\s+(admins?|administrators?|staff|insiders?)|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin))\s+(deleting|changing|encrypting|altering|modifying|wiping|overwriting|destroying|tampering\s+with)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?|(being\s+)?(deleted|changed|altered|modified|tampered\s+with|overwritten|wiped|destroyed|erased)(\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))*(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|being\s+encrypted(\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))*(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|encrypted((\s+(or|and)\s+(deleted|changed|altered|modified|encrypted|tampered\s+with|overwritten|wiped|destroyed|erased))+(\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))?|\s+by\s+(ransomware|malware|attackers?|hackers?|insiders?|admins?|administrators?|criminals?|an?\s+(attacker|hacker|insider|admin|administrator|criminal|rogue\s+admin)|rogue\s+admins?))|(unauthori[sz]ed\s+|accidental\s+|malicious\s+)?(deletions?|deleting|tampering|modifications?|modifying|alterations?|altering|changes?|changing|overwriting|wiping|destruction|destroying|erasure|erasing)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?)|encrypt(ion|ing)(\s+((to|of)\s+)?(them|the\s+backups|backups|the\s+data|data|it))?|(an?\s+|the\s+)?(attackers?|hackers?|insiders?|admins?|administrators?|criminals?|malware|(rogue|malicious)\s+(admins?|administrators?|insiders?)|rogue\s+staff)(\s+with\s+(stolen\s+)?(admin|administrator)\s+(rights|access|accounts?))?))*)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)(((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa|even|for)\b)(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through|even|for)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "name what the lock stops happening to the backups, or the attack that would do it, not a disaster such as a fire."

[[check.items]]
label = "Power for Brisbane's dock office through the blackout"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?(\s*,)?\s+(and|plus|with|backed\s+by)\s+(an?\s+)?(ups|uninterruptible\s+power\s+supply)(\s+\(ups\))?(\s+(for|to\s+(cover|bridge))\s+the\s+(gap|start|switchover|start-?up))?(\s+(for|to|until|while|in|during|bridging|covering|carrying)\b.*)?|(an?\s+)?(ups|uninterruptible\s+power\s+supply)(\s+\(ups\))?(\s+(for|to\s+(cover|bridge))\s+the\s+(gap|start|switchover|start-?up))?(\s*,)?\s+(and|plus|then|with|bridging\s+to|until|to\s+bridge\s+to|feeding|backed\s+by)\s+(an?\s+|the\s+)?((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?|(an?\s+)?(ups|uninterruptible\s+power\s+supply)(\s+\(ups\))?(\s+(for|to\s+(cover|bridge))\s+the\s+(gap|start|switchover|start-?up))?\s+bridging\s+the\s+(gap|start)\s+until\s+(the\s+|a\s+)?((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?(\s+(starts|is\s+running|runs|takes\s+over))?|((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?\s*(\+|&|/)\s*(an?\s+)?(ups|uninterruptible\s+power\s+supply)(\s+\(ups\))?(\s+(for|to\s+(cover|bridge))\s+the\s+(gap|start|switchover|start-?up))?|(an?\s+)?(ups|uninterruptible\s+power\s+supply)(\s+\(ups\))?(\s+(for|to\s+(cover|bridge))\s+the\s+(gap|start|switchover|start-?up))?\s*(\+|&|/)\s*(an?\s+)?((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?|((backup|standby|diesel|petrol|power|emergency|portable|on[\s-]?site)\s+)*(generators?|gen[\s-]?set|generator\s+set)(\s+for\s+(\d+|eight|8)\s+hours?)?))((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)(((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|not|unlike|via|in|from|of|by|against|with|through|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|ups\b|batteries\b|eight\b|\d)(\P{L}.*)?)?|\s*\(.*|\s+(because|since|via|in|from|of|by|not|unlike|against|with|through)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "eight hours is far beyond what batteries are for. What runs for hours?"

[[check.items]]
label = "Stretch: availability from your MTBF and MTTR (a percentage to one decimal place)"
match = "number"
expected = "97.1"
hint = "MTBF divided by MTBF plus MTTR, times 100, rounded only at the end."
optional = true
+++
# Project: recovery plan

## Concept

This is the chapter's project. There's no new idea in it. Sam has drafted Larkspur's recovery plan for the booking system, and Hollin's auditor wants every figure in it worked out. Tom wants your answers first.

## Example

One line from a community radio station's plan, and one box of its review:

> Transmitter: must stay on air through the 30 seconds the station's generator takes to start.

| Box | Answer |
|---|---|
| Power for the gap | a UPS |

Seconds to bridge, not hours to run: a UPS. Read each line of the plan for the target it sets or the figure it gives, then work out what it needs.

## Try it

Sam's draft, as of 3 November:

```
BOOKING RECOVERY PLAN (draft 2)
Targets   running again within 30
          minutes; at most 5
          minutes of bookings lost
Site      the second cloud
          provider's Melbourne
          region; how much runs
          there all the time is
          still to be agreed
          with Hollin
Backups   full every Friday night,
          incremental every other
          night; copied to the
          second provider and
          locked for 30 days
Servers   3 booking servers, 800
          hours' running each;
          6 failures between them
Repairs   the last three took 9,
          14 and 13 hours
Depots    Brisbane's dock office
          must keep taking
          bookings through storm
          blackouts of up to 8
          hours
```

Fill in the boxes:

1. the kind of recovery site the targets need;
2. how many backup sets Sam must restore if booking's database fails on a Wednesday morning (a whole number);
3. the booking servers' MTBF, in hours;
4. the MTTR from the last three repairs, in hours;
5. what the 30-day lock protects the backups from;
6. the power Brisbane's dock office needs through a blackout.

**Stretch goal:** from your MTBF and MTTR, what is the booking servers' availability, as a percentage to one decimal place? It's optional, and the project passes without it.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

For the numbers, work from the plan's own figures: every server's hours, every repair, and the nights from the last full backup. For the lock, ask what it stops anyone doing to the backups.

## Check

Six required boxes and one stretch, each matched on its own, ignoring capitals; each word answer may have a lead-in (it's, the, a) and a short reason after it (after punctuation, or after a word such as because, since or not):

- the site: hot (also hot site, hot-site, a hot site, hot recovery site, hot DR site, a hot standby site, and a reason after it such as "to meet the RTO", "for a 30 minute RTO", "at Melbourne" or "30 minute RTO"; after to, for, given or at the reason must start like one: "to" takes meet, hit, reach, match or achieve, and "at" takes Melbourne or a number, so "hot site to cold", "hot site to be cold" and "hot site at the cold site" fail): only a running copy with current data is back within 30 minutes, and its current copy also meets the 5-minute RPO; the nightly backups are for restores. Warm and cold fail (hours and days), and so do "hot or warm" and a bare "hot standby": a hot standby is a single server waiting to take over, and the box asks for the kind of site;
- the sets: 5, as a number (5, five, 5 sets): Friday's full, then the Saturday, Sunday, Monday and Tuesday night incrementals. 4 and 6 fail (one night too few or too many: Wednesday night's backup never ran), and 2 fails (the count for differentials);
- the MTBF: 400, as a number (400, 400 hours): 3 × 800 = 2,400 operating hours, ÷ 6 failures. 133.3 fails (one server's 800 hours ÷ 6), and so do 2,400 (not divided), 0.0025 (the division swapped) and 4,800 (one server's hours × the failures);
- the MTTR: 12, as a number (12, 12 hours): (9 + 14 + 13) ÷ 3 = 36 ÷ 3. 36 fails (the total, not divided), 13 fails (the middle one), and 14, 9 and 3 fail;
- the lock: ransomware, or what it would do (also deletion or deletions, tampering, modification, changes, deleted or changed, with or without "being", being encrypted, encrypted or encryption by ransomware, a participle pair such as "deleted or encrypted", accidental or unauthorised changes, and an attacker, malware, an insider or a rogue admin deleting, changing or encrypting them; two of these joined by and, or or a comma pass too, and so does one of them joined by an attacker, as in "ransomware or an attacker with stolen admin rights"; a reason such as "even by admins" or "for 30 days" may follow): locked backups can't be changed or deleted, by anyone, for 30 days. Malware, hackers or attackers alone fail (say what they'd do: most malware never touches backups), and so do a bare "encryption" and a bare "encrypted" (encrypting backups is good practice: say by whom). Hardware failure, fire, flood, theft and corruption fail: a lock stops changes, not disasters;
- the power: a generator (also generators, a backup, standby or diesel generator, a power generator, a generator set, a generator for 8 hours, and a generator with a UPS for the gap, a UPS for the gap and a generator, or a UPS bridging the gap until the generator starts, since a UPS bridges the start; a reason such as "UPS batteries only last minutes" may follow): eight hours is a generator's job. A UPS alone, batteries, a redundant power supply, a surge protector and "a generator or a UPS" fail: batteries last minutes, and the other two don't help in a blackout;
- stretch: 97.1, as a number (97.1, 97.1%): 400 ÷ (400 + 12) = 400 ÷ 412 = 0.97087…, which is 97.1% to one decimal place. 97.0 and 97 fail (1 − 12 ÷ 400, a shortcut that drops the repair time from the cycle, or 0.97 rounded too early), and so do 97.09 and 97.087 (not rounded to one decimal place) and 0.971 (the fraction).

It draws on: Recovery sites; Power; Backup types; Incremental restore; MTBF and MTTR; and Availability maths.
