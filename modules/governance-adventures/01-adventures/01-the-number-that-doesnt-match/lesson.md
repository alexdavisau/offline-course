+++
key = "the-number-that-doesnt-match"
work_area = "story"

[check]
type = "answer"
# Accepts $4.46m, 4.46m, 4.46 mil, $4.46mn, 4.46 million (dollars),
# $4,460,000(.00), 4460000, with an optional AUD or A$, "Finance's" or "the"
# in front, "net", "figure" or "revenue" after, and a reason after a
# separator or "because". The reason may hold no digits, so a second figure
# fails. A bare 4.46 fails: the unit is part of the figure.
match = "regex"
expected = '''(?i)((it[’']?s|finance[’']?s|the)\s+)?(aud\s?|a?\$\s?)?(4\.46\s?(m|mn|mil|million)|4,460,000(\.00)?|4460000(\.00)?)(\s?(dollars|aud))?(\s+net)?(\s+(figure|revenue))?(\s*[,;(—–-][^0-9]*|\s+(because|since|as)\b[^0-9]*)?'''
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
