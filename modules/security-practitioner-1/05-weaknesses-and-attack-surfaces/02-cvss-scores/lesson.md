+++
key = "cvss-scores"
work_area = "answer"

[check]
type = "answer"
# The band's name, critical, with "band", "severity", "rating" or "level"
# after it, "CVSS" before it, "in" or "the band is" in front ("in the
# critical band", "the band is critical"); lead-ins and a reason allowed, as
# in every word answer in this course ("critical, 9.0 is in 9.0 to 10.0",
# "critical (9.0)", "critical at 9.0"). Another band fails, and so does any
# answer that names a second band after it, even to rule it out ("critical
# (or high)", "critical, not high"): a word after critical may not be high,
# medium, low or none.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?band\s+is\s+|in\s+)?(the\s+|a\s+)?(cvss\s+)?critical(\s+(band|severity|rating|level|range|one|score|flaw|finding|vulnerability)(\s+band)?)?(((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|the|score|cvss|9|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b|$)|\s*\(|\s+(because|since|at|with|by|as)\b)(?:(?:[\p{L}0-9]{1,2}|[\p{L}0-9]{5}|[\p{L}0-9]{7,}|[\p{L}0-9--[l]][\p{L}0-9]{2}|l[\p{L}0-9--[o]][\p{L}0-9]|lo[\p{L}0-9--[w]]|[\p{L}0-9--[hn]][\p{L}0-9]{3}|h[\p{L}0-9--[i]][\p{L}0-9]{2}|hi[\p{L}0-9--[g]][\p{L}0-9]|hig[\p{L}0-9--[h]]|n[\p{L}0-9--[o]][\p{L}0-9]{2}|no[\p{L}0-9--[n]][\p{L}0-9]|non[\p{L}0-9--[e]]|[\p{L}0-9--[m]][\p{L}0-9]{5}|m[\p{L}0-9--[e]][\p{L}0-9]{4}|me[\p{L}0-9--[d]][\p{L}0-9]{3}|med[\p{L}0-9--[i]][\p{L}0-9]{2}|medi[\p{L}0-9--[u]][\p{L}0-9]|mediu[\p{L}0-9--[m]])(?:[^\p{L}0-9]|$)|[^\p{L}0-9])*)?'''
match = "regex"
hint = "a maker's own word isn't the CVSS band. Find the score in the table, and name only that band: another band's word, even in a reason (\"the impact is high\"), fails."
+++
# CVSS scores

## Concept

**CVSS** (the Common Vulnerability Scoring System) gives a vulnerability a **base score** from 0 to 10, and a **vector**: the answers that produced it.

```
AV:N/AC:L/PR:N/UI:R
```

reads: **attack vector** network (N; also adjacent A, local L, physical P), **attack complexity** low, **privileges required** none, **user interaction** required (R). Later parts give the harm to confidentiality, integrity and availability.

| Band | Base score |
|---|---|
| none | 0.0 |
| low | 0.1 to 3.9 |
| medium | 4.0 to 6.9 |
| high | 7.0 to 8.9 |
| critical | 9.0 to 10.0 |

Version 3.1 is what most tools print. Version **4.0** (2023) is in use beside it: it adds metrics such as attack requirements, and keeps the same scale and bands.

A maker's own label ("Important", "High") is its own rating, not the CVSS band: read the number.

## Example

A library's catalogue search has this finding:

```
score: 5.4
AV:N/AC:L/PR:N/UI:R/S:U/C:L/I:L/A:N
```

Anyone on the internet can try it (AV:N), it's easy (AC:L) and needs no account (PR:N), but a member has to click a crafted link (UI:R), and the harm to confidentiality and integrity is low (C:L, I:L). 5.4 sits in 4.0 to 6.9: **medium**, whatever the maker calls it.

## Try it

Sam's scanner reports a flaw in the dock servers' remote management agent:

```
VULN-0237
score: 9.0
AV:N/AC:H/PR:N/UI:N/S:C/C:H/I:H/A:H
```

The maker's advisory calls it "High". Which CVSS band is it in? Type the band's name, and no other band's word, even in a reason, then press **Check**. Press **Reset** to clear your answer.

## Hint

The maker's "High" and the H letters in the vector aren't the band. Look up 9.0 in the table.

## Check

The answer must be critical (also accepted, ignoring capitals: the critical band, critical severity, CVSS critical, lead-ins such as It's critical, in the critical band or the band is critical, and critical followed by a reason, such as critical (9.0) or critical, because 9.0 is the start of the band). High fails: it's the maker's own label and the band below, 7.0 to 8.9. Medium, low and none fail, and so does any answer that also names another band's word, even to rule it out or in a reason (critical or high, critical, not high, critical, as the impact is high). The score sits exactly on the band's lower edge, 9.0, so a learner who reads 9.0 as the top of high fails.
