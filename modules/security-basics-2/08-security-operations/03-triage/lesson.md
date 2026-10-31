+++
key = "triage"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((option|line|incident|sentence|extract|alert)\s+)?\(?b\)?((\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*|\s*\(\s*|\)\s+)((i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?|a\s+(i\b|\p{L}{4,}|[\p{L}--[aAoO]]\p{L}{1,2}|a[\p{L}--[nN]]\p{L}?|an[\p{L}--[dD]]?|o[\p{L}--[rR]]\p{L}?))(\P{L}.*)?)?|\s+is\s+(correct|right|the\s+(answer|one|best|right\s+one|correct\s+one))\b.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|she|he|this|that|there|her|his)\b.*)?'''
match = "regex"
hint = "which one is impossible travel, with data leaving afterwards?"
+++
# Triage: what to handle first

## Concept

A busy system raises many **events**, and only a few are real **incidents** (events that harm, or threaten, security). **Triage** sorts them:

- **Impact and urgency**: how much harm, and how soon? Handle the worst and fastest-moving first.
- **Correlate**: several alerts about one account or one device are often one incident. Treat them together.
- **Let routine blocks pass**: when a control already stopped something ordinary, log it and move on.
- **Escalate** what needs a person to decide.

Teams write **use cases**: patterns worth an alert. One is **impossible travel**: one account signing in from two places too far apart to travel between in the time.

## Example

A school's alert list one morning: a student's password typed wrong twice, the web filter blocking a gaming site, and the head of finance's account signing in from overseas at 2 am while she's at home asleep.

The overseas sign-in could mean someone else has her login, and it reaches the school's money: the **finance account** comes first.

## Try it

Larkspur's morning alerts. Which does Tom handle first?

- **(a)** the firewall blocked a routine scan from the internet
- **(b)** an admin account signed in from two countries 20 minutes apart, then exported the customer list
- **(c)** one mistyped password

Type the letter, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be b (also accepted: (b), b), option b, B, lead-ins such as It's b, and b followed by a reason). a fails: a control already stopped it. c fails: one mistyped password is ordinary.
