+++
key = "the-friday-change"
work_area = "story"

[check]
type = "answer"
# The handheld scanners, in the forms people write them: handheld or
# hand-held scanner(s) or device(s), scanner(s), scanner devices,
# handheld(s), depot, warehouse or barcode scanners, the 180 scanners, all
# the scanners, the scanners at (the) depots; lead-ins and a reason allowed,
# as in every word answer in this course.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((all\s+)?(the\s+)?(180\s+)?((depot|warehouse|barcode)\s+)?(hand[\s-]?held\s+(scanners?(\s+devices?)?|devices?)|scanners?(\s+devices?)?|hand[\s-]?helds?)(\s+(at|in)\s+(the\s+|each\s+|all\s+)?depots?)?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben|sam|ana|hugo|rosa)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "it's what failed in staging, and what Ben looks after."
+++
# The Friday change

## Brief

You're Larkspur Freight's security analyst. It's Friday, 3 pm.

Sam Whitlock, the platform engineer, messages you: he wants to raise the tracking API's minimum TLS version from 1.0 to 1.2 before the weekend. TLS 1.0 is old and weak, and getting rid of it is the right idea. He'd like your nod so he can do it at 6 pm tonight.

Work out whether the change is ready, and see it through.

## Final question

Which devices depended on the old protocol?

## Hint

Look in **What you know** for what failed in staging, and why.
