+++
key = "the-invoice-that-wasnt"
work_area = "story"

[check]
type = "answer"
# A forwarding rule, in its common names: forwarding rule, mail or email
# forwarding rule, auto-forward(ing) rule, inbox rule, mailbox rule, or a
# rule that forwards (his) emails; lead-ins and a reason allowed, as in
# every word answer in this course.
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?(((e-?mail|mail|inbox|mailbox)\s+)?(auto[\s-]?)?forward(ing)?\s+rule|(inbox|mailbox|e-?mail|mail)\s+rule|rule\s+(that\s+forwards|to\s+forward|forwarding)(\s+(his\s+|kenji[’']?s\s+|the\s+|supplier\s+)*(e-?mails?|mail|copies))?|rule\s+that\s+(sends|copies|forwards)\b.*|(e-?mail\s*|auto[\s-]?)forward(ing|s)?)(\s+(to|that|which|on|for|sending|forwarding|forwards|copying)\b.*)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "it's what Tom found on Kenji's mailbox, sending copies of supplier emails to an outside address."
+++
# The invoice that wasn't

## Brief

You're Kenji Mori, finance officer at Larkspur Freight. It's Monday, 9.10 am.

An email has arrived "from Coastline Packaging accounts". Coastline is a real supplier: Larkspur has paid them for years. The email says their bank has changed, and invoice 5120 for $38,400 must be paid to the new account today.

Work out what's going on, and deal with it.

## Final question

What had the attacker set up on Kenji's mailbox to read his supplier emails?

## Hint

Look in **What you know** for what Tom found on Kenji's mailbox.
