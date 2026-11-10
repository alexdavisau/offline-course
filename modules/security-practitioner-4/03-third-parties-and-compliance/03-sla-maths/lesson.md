+++
key = "sla-maths"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "Allowed downtime a month, in minutes to one decimal place"
match = "number"
expected = "43.2"
hint = "turn the month the SLA counts into minutes, then take the share that may be down. Round only at the end."

[[check.items]]
label = "September's availability, as a percentage to three decimal places"
match = "number"
expected = "99.907"
hint = "count only the downtime the SLA counts. Clause 6 says which maintenance it leaves out."

[[check.items]]
label = "Service credit owed for September, as a percentage of the fee"
match = "regex"
expected = '''(?i)((i\s+think|i[’']?d\s+say|i\s+would\s+say|my\s+answer\s+is|the\s+answer\s+is|it[’']?s|it\s+is|that[’']?s|that\s+is|this\s+is|answer:?|(the\s+)?(service\s+)?credit(\s+owed)?(\s+(is|=)|\s*[:=]))[\s,]+)*((0+(\.0+)?\s*(%|per\s*cent|percent)?|zero(\s*(%|per\s*cent|percent))?)(\s+of\s+(the|its|september[’']?s)(\s+month[’']?s)?\s+fee)?|(none|nil|nothing)(\s+(is\s+)?(owed|due))?(\s+at\s+all)?|not\s+(owed|due)|no(\s+service)?(\s+credits?)?(\s+(is\s+)?(owed|due))?(\s+at\s+all)?)((\s*[,;—–]\s*|\s+-+\s*)not\s+(([$]?[1-9]\d*(\.\d+)?\s*(%|per\s*cent|percent)?|(a\s+)?(5|10|15|20|25)(\s*(%|per\s*cent|percent))?\s+credit))(\P{L}.*)?|(\s*[,;:.]+\s*|\s*[—–]+\s*|\s+-+\s*)((i|because|since|as|so|it|its|it[’']s|this|that|they|there|my|which|when|where|he|she|the|september|availability|target|sla|met|maintenance|planned|only|kenji|tom|hugo|rosa|margaret)\b(\P{L}.*)?)?|\s*\(.*|\s+(because|since)\b.*|\s+as\s+(it|its|the|they|their|she|he|this|that|there|her|his)\b.*)?'''
hint = "compare your availability with the target before you look at the credit table."
+++
# SLA maths

## Concept

An SLA's percentage only means something as time. Over a period:

```
allowed downtime =
  minutes in the period
  × (1 − availability)
```

A 30-day month has 30 × 24 × 60 = 43,200 minutes. Use the period the contract states, not one you assume.

To judge a period against the SLA, count only the downtime it counts. Most leave out **planned maintenance** announced in time; any other outage counts, whatever the supplier calls it. Then:

```
availability =
  (minutes − counted downtime)
  ÷ minutes
```

Compare that with the target, rounding only at the end: a near miss rounded early can look like a pass. Below it, the SLA's remedy applies, usually a **service credit**: a share of the fee back. Checking a vendor's figures yourself like this is **service-level monitoring**.

**Availability maths** worked availability out from MTBF and MTTR. This works from a contract and a log.

## Example

A library's catalogue host promises 99.5% over each 7-day week.

The week has 7 × 24 × 60 = 10,080 minutes, so the host may be down 10,080 × 0.005 = **50.4 minutes**.

Last week the catalogue was down 35 minutes unplanned, and 20 minutes for maintenance announced a fortnight before, which the SLA leaves out. Availability = (10,080 − 35) ÷ 10,080 = 0.996528…, or **99.653%**: the target was met.

## Try it

Kenji pays the payroll provider each month. Its SLA:

```
PAYROLL SLA, CLAUSE 6
Target   99.9% of each month,
         counted as 30 days
Excluded maintenance announced
         5 or more days ahead
Credit   10% of the month's fee
         below 99.9%;
         25% below 99.0%
```

The provider's September log:

```
 3 Sep  outage         12 min
10 Sep  maintenance    30 min
        (announced 1 Sep)
17 Sep  outage         19 min
24 Sep  outage          9 min
```

Kenji has added up the log and plans to claim 10% of September's fee.

Fill in the three boxes:

1. the downtime the SLA allows a month, in minutes to one decimal place;
2. September's availability as the SLA counts it, as a percentage to three decimal places (the % sign is optional);
3. the service credit owed for September, as a percentage of the fee.

Press **Check** as often as you like; each box ticks off on its own. Press **Reset** to clear your answers.

## Hint

Read clause 6's Excluded line before adding up the log.

## Check

| Box | Accepted |
|---|---|
| Allowed downtime | 43.2, 43.20, 43.2 minutes |
| September's availability | 99.907, 99.907% |
| Credit | 0, 0%, 0% of the fee, zero, none, nothing owed, not owed, no credit, and a reason or a contrast ("0%, not 10%") after it |

Allowed downtime: 30 × 24 × 60 = 43,200 minutes, × (1 − 0.999) = 43,200 × 0.001 = 43.2.

- 44.64 fails: a 31-day month (44,640 minutes). The SLA counts every month as 30 days.
- 525.6 fails: a 365-day year (525,600 minutes). The SLA's period is the month.
- 43156.8 fails: that's the time up, 43,200 × 0.999, not the time down.
- 432 fails: 0.01 used for 99.9%. 1 − 0.999 is 0.001.
- 0.72 fails: that's hours (720 × 0.001). The box asks for minutes.
- 42 fails: 0.72 hours rounded to 0.7 too early, then turned into minutes.
- 43 fails: not to one decimal place.

September's availability: the 10 September maintenance was announced nine days ahead, so it's left out. Counted downtime is 12 + 19 + 9 = 40 minutes, and (43,200 − 40) ÷ 43,200 = 0.999074…, which is 99.907%.

- 99.838 fails: the maintenance counted (70 minutes).
- 99.9 and 99.91 fail: rounded too far (99.91 is also what a 31-day month gives).
- 99.907407 fails: not rounded to three decimal places.
- 0.999 fails: the fraction, not the percentage.
- 0.093 fails: the share of time down, not up.

Credit: 99.907% is at or above 99.9%, so the target was met and nothing is owed. 10 fails: that's Kenji's claim, which counts the announced maintenance. 25 fails: that tier starts below 99.0%. Any amount above zero fails.
