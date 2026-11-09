+++
key = "alert-tuning"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Item 1"
question = """Last week's alerts from Larkspur's SIEM, by rule, after Tom's team had triaged each one:

```
rule               fired  true
vpn-new-country      220     6
admin-after-hours     90    18
dns-long-query        60     6
usb-on-server         30    10
```

What was last week's precision?"""
hint = "precision is about the whole queue: every true alert over every alert, whichever rule raised it."

[[check.items.options]]
text = "16.5%, the average of the four rules' own precisions"
why = "Averaging the rules gives the small usb-on-server rule as much weight as vpn-new-country, which fired seven times as often."

[[check.items.options]]
text = "90%, since 360 of the 400 alerts were false"
why = "That's the share of false alerts, the noise, not the share that were true."

[[check.items.options]]
text = "11.1%, the 40 true alerts against the 360 false ones"
why = "Precision divides by all the alerts, true and false, not by the false ones."

[[check.items.options]]
text = "10%, the 40 true alerts out of all 400 raised"
correct = true
why = "6 + 18 + 6 + 10 = 40 true alerts, and 220 + 90 + 60 + 30 = 400 in all: 40 ÷ 400 × 100 is 10%."

[[check.items]]
label = "Item 2"
question = """admin-after-hours fires when an admin account signs in between 22:00 and 06:00. Sam patches servers in the change window Hugo's board approves for Tuesday nights, and 60 of last month's 70 alerts from the rule were Sam on those nights. The other 10 included an old contractor account signing in at 02:00 on a Saturday.

Which change removes the noise without hiding what the rule is for?"""
hint = "the noise has an exact shape: one account, one approved window. Which change matches only that shape?"

[[check.items.options]]
text = "suppress it for Sam's account at all hours, since he's the platform engineer"
why = "Then a thief using Sam's account at 03:00 on a Sunday raises nothing: a false negative."

[[check.items.options]]
text = "suppress it for Sam's account during the approved Tuesday change window only"
correct = true
why = "That removes exactly the known-good pattern, one account in one approved window, and every other night-time admin sign-in still alerts."

[[check.items.options]]
text = "turn the rule off on Tuesday nights, when most of its alerts happen"
why = "That hides every admin sign-in on Tuesday nights, including a stolen account's, not just Sam's work."

[[check.items.options]]
text = "send the rule's alerts to a weekly report instead of the analysts' queue"
why = "The contractor account's 02:00 sign-in would wait up to a week for anyone to see it."

[[check.items]]
label = "Item 3"
question = """dns-long-query fired 60 times last week; 6 were true, all data being tunnelled out inside DNS names of 120 to 180 characters. Larkspur's longest normal query name last week was 90 characters. Sam proposes four changes.

Which one would turn true alerts into false negatives?"""
hint = "compare each change with the six true alerts' numbers. Which one would the tunnelling have slipped under?"

[[check.items.options]]
text = "group repeat alerts from the same PC within ten minutes into one alert"
why = "Grouping cuts repeats of one event; the tunnelling would still raise one alert per PC."

[[check.items.options]]
text = "skip queries to Larkspur's own mail and booking domains, 40 of last week's false ones"
why = "Those are known-good destinations, exactly listed; queries to any other domain still alert."

[[check.items.options]]
text = "alert only on names longer than 200 characters, well clear of normal traffic"
correct = true
why = "All six true alerts had names of 120 to 180 characters, so a 200-character threshold would have let every one through unseen: false negatives."

[[check.items.options]]
text = "add the PC's name and its user to each alert, so triage is quicker"
why = "Extra detail changes nothing about which queries alert."
+++
# Tuning alerts

## Concept

After triage each alert is **true** (something really happened) or **false** (noise). **Precision** is the share that were true:

precision = true alerts ÷ all alerts × 100

Low precision buries the real alerts in noise (alert fatigue, from Security basics). **Alert tuning** raises it, and good tuning is narrow:

- suppress a **known-good** pattern exactly: this job, this account, this window, written down with an owner;
- group repeats of one event into one alert;
- set a threshold from what normal is measured to be.

Bad tuning is broad: a rule turned off, an account excluded at all hours, a threshold raised past what an attack needs. The noise goes, and true alerts go with it. They become **false negatives**: attacks that raise no alert, so nobody ever counts them.

## Example

A dental practice's rule "sign-in after 8 pm" raised 80 alerts last month, and 4 were true: a precision of 4 ÷ 80 × 100 = 5%. Most false ones were the cleaner's account between 8 and 10 pm on Mondays, the cleaning roster's shift. Suppressing that account in that shift is narrow; excluding the cleaner's account altogether would blind the rule to anyone who stole it.

## Try it

Read the three questions, pick an answer for each, then press **Check**. Press **Reset** to clear your picks.

## Check

Three questions, four options each.

| Item | Asks about |
|---|---|
| 1 | Last week's precision from a table of four rules |
| 2 | Tuning admin-after-hours for Sam's change window |
| 3 | The tuning change that loses true alerts |

Item 1: 10% (40 true of 400) is the only right pick. The average of the rules' own precisions (16.5%) is the tempting trap; 90% is the false share and 11.1% divides by the false alerts only.

Item 2: suppressing Sam's account in the approved Tuesday window only is the only right pick. Suppressing his account at all hours is the tempting trap: a stolen account goes unseen. Turning the rule off on Tuesdays and a weekly report hide true alerts too.

Item 3: the 200-character threshold is the only right pick: every true alert was 120 to 180 characters. Skipping Larkspur's own domains is the tempting wrong pick (it is narrow and listed); grouping repeats and adding detail lose nothing.
