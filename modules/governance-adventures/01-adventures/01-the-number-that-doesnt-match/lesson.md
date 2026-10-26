+++
key = "the-number-that-doesnt-match"
work_area = "story"

[check]
type = "answer"
# Accepts $4.46m, 4.46m, 4.46 mil, $4.46mn, 4.46 million (dollars),
# $4,460,000(.00), 4460000, with an optional AUD or A$; in front, "it's",
# "Finance's" or "the", then "endorsed", "net", "revenue", "figure", "is",
# "of" or "was", and a comma or colon ("Net $4.46m", "the endorsed figure,
# $4.46m"); after, "net", "figure" or "revenue", and a reason after a
# separator or "because". The reason may hold no digits, so a second figure
# fails, and none of the words or, but, if, maybe, unless, so a hedge fails.
# (The long group is "any word but those five", spelt out letter by
# letter, because the regex engine has no lookahead.) A bare 4.46 fails:
# the unit is part of the figure.
match = "regex"
expected = '''(?i)((it[’']?s|finance[’']?s|the)\s+)?(endorsed\s+)?(net\s+)?(revenue\s*)?(figure\s*)?((is|of|was)\s+)?([,:]\s*)?(aud\s?|a?\$\s?)?(4\.46\s?(m|mn|mil|million)|4,460,000(\.00)?|4460000(\.00)?)(\s?(dollars|aud))?(\s+net)?(\s+(figure|revenue))?((\s*[,;:(—–-]|\s+(because|since|as)\b)([^0-9a-z]|\b(?:[[a-z]--[bimou]][a-z]*|b(?:[[a-z]--[u]][a-z]*|u(?:[[a-z]--[t]][a-z]*|t[a-z]+)?)?|i(?:[[a-z]--[f]][a-z]*|f[a-z]+)?|m(?:[[a-z]--[a]][a-z]*|a(?:[[a-z]--[y]][a-z]*|y(?:[[a-z]--[b]][a-z]*|b(?:[[a-z]--[e]][a-z]*|e[a-z]+)?)?)?)?|o(?:[[a-z]--[r]][a-z]*|r[a-z]+)?|u(?:[[a-z]--[n]][a-z]*|n(?:[[a-z]--[l]][a-z]*|l(?:[[a-z]--[e]][a-z]*|e(?:[[a-z]--[s]][a-z]*|s(?:[[a-z]--[s]][a-z]*|s[a-z]+)?)?)?)?)?)\b)*)?'''
hint = "it's the endorsed, net figure the data's owner confirmed. Write it as an amount, such as $1.23m."
+++
# The number that doesn't match

## Brief

You're three weeks into your job as an analyst. It's Tuesday morning, and the CEO's dashboard shows September revenue 8% above the month-end figure Finance reported. The board pack locks on Thursday. Jordan Ellis built the dashboard, and he left the company last month.

Find out which number is right, and why they differ, before the pack goes out.

## Final question

Which revenue figure goes in the board pack?

## Hint

The figure the board should see is the one from the endorsed source, on the business glossary's definition of revenue, and confirmed by the data's owner.
