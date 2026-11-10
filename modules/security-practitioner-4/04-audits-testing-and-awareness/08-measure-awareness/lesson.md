+++
key = "measure-awareness"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "August's click rate, as a percentage"
match = "number"
expected = "15"
hint = "divide by everyone the round was sent to, then turn the fraction into a percentage."

[[check.items]]
label = "August's report rate, as a percentage"
match = "number"
expected = "20"
hint = "the same base as the click rate: everyone the round was sent to."

[[check.items]]
label = "Is Kenji right that the training works? (yes or no)"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*(no|nope|not\s+really|not\s+quite|not\s+at\s+all|(he[’']?s\s+|he\s+is\s+)?wrong|worse|he\s+is\s+not(\s+right)?|he[’']?s\s+not(\s+right)?|he\s+isn[’']?t(\s+right)?|he[’']?s\s+wrong|he\s+is\s+wrong|((it|the\s+report(ing)?\s+rate|(the\s+)?report(ing|s))\s+)?got\s+worse|(it|the\s+training)\s+(isn[’']?t|is\s+not|didn[’']?t|doesn[’']?t|does\s+not|did\s+not|hasn[’']?t|has\s+not)(\s+work(ing|s|ed)?)?|(it|the\s+training)[’']s\s+not(\s+working)?|(the\s+)?report(ing)?\s+rate\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|(the\s+)?report(ing|s)\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|clicks\s+fell,?\s+but\s+report(s|ing)\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|fewer\s+(people\s+|staff\s+)?reported|(people|staff)\s+reported\s+less|no\s*[,;:.—–-]?\s*(not\s+really|he\s+is\s+not(\s+right)?|he[’']?s\s+not(\s+right)?|he\s+isn[’']?t(\s+right)?|he[’']?s\s+wrong|he\s+is\s+wrong|((it|the\s+report(ing)?\s+rate|(the\s+)?report(ing|s))\s+)?got\s+worse|(it|the\s+training)\s+(isn[’']?t|is\s+not|didn[’']?t|doesn[’']?t|does\s+not|did\s+not|hasn[’']?t|has\s+not)(\s+work(ing|s|ed)?)?|(it|the\s+training)[’']s\s+not(\s+working)?|(the\s+)?report(ing)?\s+rate\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|(the\s+)?report(ing|s)\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|clicks\s+fell,?\s+but\s+report(s|ing)\s+(fell|dropped|halved)((\s+from\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?(\s+to\s+\d+(\.\d+)?(\s*(%|per\s*cent|percent))?)?|\s+and\s+(were|got)\s+slower)|fewer\s+(people\s+|staff\s+)?reported|(people|staff)\s+reported\s+less))((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "the click rate isn't the only line that changed between May and August."

[[check.items]]
label = "The metric Tom's report should lead with"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?)[\s,]+)*((the\s+)?(report(ing)?\s+rate|rate\s+of\s+reporting|reporting|reports|(median\s+)?time\s+to\s+(the\s+)?(first\s+)?report(ing|s)?|report(ing)?\s+rate\s+and\s+(the\s+)?time\s+to\s+(the\s+)?(first\s+)?report|time\s+to\s+(the\s+)?(first\s+)?report\s+and\s+(the\s+)?report(ing)?\s+rate|how\s+many\s+(people\s+|staff\s+)?report(ed)?|how\s+(fast|quickly)\s+(people\s+|staff\s+)?report(ed)?|(percentage|share|proportion|percent)\s+(of\s+(people|staff)\s+)?(who\s+)?reported(\s+it)?)((\s*[,;]\s*|\s+)(not|rather\s+than|over|before)\s+(the\s+)?click(s|\s+rate)|\s*\(\s*\d+(\.\d+)?\s*(%|minutes?|mins?)?\s*\))?)((\s*[,;:—–]\s*|\s+-+\s*|\s+)(because|since|as)\s.+)?'''
hint = "which measure shows people defending, rather than only not falling for it?"
+++
# Measuring awareness

## Concept

An awareness programme is judged by its **metrics**, worked out for each simulation round on one base: everyone the email was sent to.

```
click rate  = clicked  ÷ sent × 100
report rate = reported ÷ sent × 100
```

**Time to report** is how long the first report took to arrive.

Clicks never reach zero, and the click rate also falls when people stop reading email at all. Reports are what defend: one early report lets the team pull the message from every mailbox. So a rising report rate and a falling time to report show a programme working.

**Managerial reports** give leaders the trend over rounds, by team, leading with reporting. **Personnel behaviour risk scoring** gives each person a score from their own results (clicks, reports, training finished), to decide who needs targeted or corrective help. The exam spells it "behavior". Scores are for support, not blame.

## Example

A sports club emails a test message to its 80 volunteers. 10 click the link and 24 report it, the first after 12 minutes.

Click rate = 10 ÷ 80 × 100 = **12.5%**. Report rate = 24 ÷ 80 × 100 = **30%**.

## Try it

The security firm's reports on two rounds of this year's phishing simulation. Each went to all 260 staff.

```
ROUND            MAY  AUGUST
Sent             260     260
Opened           198     208
Clicked           65      39
Reported         104      52
First report
after (min)        6      41
```

Kenji reads the click rates, 25% in May and lower in August, and tells Margaret the training works.

Fill in the four boxes:

1. August's click rate, as a percentage (the % sign is optional);
2. August's report rate, as a percentage;
3. whether Kenji is right that the training works, yes or no;
4. the metric Tom's managerial report to Margaret should lead with.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Work both rates out for May too, and read the last line, before you decide whether August was better.

## Check

| Box | Accepted, ignoring capitals |
|---|---|
| Click rate | 15, 15%, 15 percent |
| Report rate | 20, 20%, 20 percent |
| Kenji | no, not really, not quite, he's wrong, he isn't right, it got worse, the training isn't working, no, reporting halved, no, clicks fell but reports halved, no, the reports halved, no, it hasn't, no, it's not working, and a reason after because (the reason isn't marked) |
| Lead metric | report rate, reporting rate, percentage reported, time to report, time to first report, both together, report rate (20%), time to report (41 minutes), report rate, not click rate |

Click rate: 39 ÷ 260 × 100 = **15**.

- 0.15 fails: the fraction, not the percentage.
- 18.75 (or 19) fails: 39 ÷ 208, the wrong base. Count everyone it was sent to, not only those who opened it.
- 75 fails: 39 ÷ 52, clickers over reporters.
- 85 fails: the share who didn't click.
- 25 fails: that's May's rate, 65 ÷ 260.

Report rate: 52 ÷ 260 × 100 = **20**.

- 0.2 fails: the fraction.
- 25 fails: 52 ÷ 208, those who opened it as the base.
- 80 fails: the share who didn't report.
- 40 fails: that's May's rate, 104 ÷ 260.

Kenji: **no**. Clicks fell from 25% to 15%, but reports halved, from 40% to 20%, and the first report took 41 minutes instead of 6. Clicks did fall for real (more people opened it in August, 208 against 198), but clicking less isn't defending: half as many reported it, and nearly seven times later, so a fake email now sits in mailboxes far longer before anyone warns the team. "Yes", "not sure" and "partly" fail.

Lead metric: the **report rate**, or **time to report**, which the click rate alone hides. Click rate, open rate and training completion fail.
