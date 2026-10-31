+++
key = "social-engineering"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(the\s+|a\s+|an\s+)?((tail[\s-]?gat(ing|e|ed)|piggy[\s-]?back(ing|ed)?)(\s*(\bor\b|\band\b|/)\s*(tail[\s-]?gat(ing|e|ed)|piggy[\s-]?back(ing|ed)?))?)((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|margaret|tom|nadia|kenji|lucia|joy|ben)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "what's the name for following someone through a secure door?"
+++
# Social engineering

## Concept

**Social engineering** is manipulating people into giving away information, access or money. It attacks people, not systems:

- **Phishing**: fake emails; **smishing**: fake text messages; **vishing**: fake phone calls.
- **Pretexting**: an invented story ("I'm from the bank's fraud team").
- **Baiting**: leaving something tempting, such as a USB stick labelled "salaries".
- **Tailgating**: following an authorised person through a secure door. When the person knowingly lets them in, it's also called **piggybacking**.
- **Impersonation**: pretending to be a technician, a courier or the boss.

The levers are urgency, authority, fear and helpfulness. AI now writes convincing messages in any style, and can clone a voice from a short recording.

## Example

A sports club's treasurer gets a phone call from someone claiming to be the club president, sounding just like him, urgently asking for a transfer before a deadline.

A fake phone call, using authority and urgency: that's **vishing**.

## Try it

Someone carrying a stack of boxes asks Ben to hold the badge-only door to the depot open behind him. What kind of social engineering is this?

Type its name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be tailgating (also accepted, ignoring capitals: tailgate, tailgated, piggybacking, piggyback, It's tailgating, and a short reason after it). Vishing fails: that's the Example's phone call. Impersonation and pretexting fail: the trick here is getting through the door behind someone.
