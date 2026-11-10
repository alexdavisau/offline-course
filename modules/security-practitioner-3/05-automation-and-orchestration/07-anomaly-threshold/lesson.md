+++
key = "anomaly-threshold"
work_area = "answer"

[check]
type = "answer"
match = "regex"
# Hour 3, however it's written: 3, 03, three, "hour 3", "03:00", "3:00",
# "3am", "3 am", "3 a.m.", with a lead-in such as "it's" or "about" allowed.
# Not the afternoon ("3 pm", "15:00"), not another hour ("hour 13", "9"),
# not the count or the threshold (63, 60), and not two hours ("3 or 9").
expected = '''(?i)((i\s+think|the\s+answer\s+is|it[’']?s|it\s+is|about|around|exactly|at)\s+)*(hour\s+)?(0?3|three)(:00)?(\s*(am|a\.m\.?))?'''
hint = "first add up all 24 hours and divide by 24. Then look for the hour that's more than three times that, not equal to it."
+++
# Spot the anomaly

## Concept

Before an AI tool learns a baseline, a simple rule can do the same job: work out what normal is, then flag what is far from it. A common first rule:

**flag any hour whose count is above three times the average hour.**

The **average** is the total divided by the number of hours. Three things trip people up:

- **above** means more than: a count exactly equal to three times the average isn't flagged;
- the rule flags the **hour**, so the answer is the hour's label, not its count;
- the hours of a day run from 00 to 23, so the first row of a table is hour 00, not hour 1.

A rule like this is cheap and clear, but it treats every hour of every day alike. A learned baseline would also know that 09:00 on a Monday is busier than 09:00 on a Sunday.

## Example

A library's self-checkout scans across one 10-hour day, by hour: 30, 40, 20, 60, 50, 90, 40, 30, 20, 20. The total is 400, so the average is 400 ÷ 10 = 40, and three times that is 120. No hour is above 120, so nothing is flagged: the 90 at the sixth hour is busy, not unusual. With a rule of twice the average (80), it would be flagged.

## Try it

Tom is trying the rule on Larkspur's VPN gateway before buying anything. Here are the VPN sign-in attempts on Monday 2 November, by hour:

| Hour | Attempts | Hour | Attempts |
|---|---|---|---|
| 00 | 4 | 12 | 26 |
| 01 | 3 | 13 | 30 |
| 02 | 2 | 14 | 34 |
| 03 | 63 | 15 | 28 |
| 04 | 3 | 16 | 22 |
| 05 | 5 | 17 | 14 |
| 06 | 12 | 18 | 8 |
| 07 | 30 | 19 | 6 |
| 08 | 48 | 20 | 5 |
| 09 | 60 | 21 | 4 |
| 10 | 38 | 22 | 3 |
| 11 | 30 | 23 | 2 |

Which hour does the rule flag? Type the hour as a whole number from 0 to 23, then press **Check**. Press **Reset** to clear your answer.

## Hint

If you have two hours, look again at the word "above". If you typed a count, the rule asks for the hour.

## Check

The answer must be hour 3, written any usual way: 3, 03, three, hour 3, 03:00, 3:00, 3am, 3 am and 3 a.m. all pass; 3 pm, 15:00 and hour 13 don't. The 24 hours total 480, so the average is 20 and three times it is 60. Hour 03 has 63 attempts, above 60. Hour 09 has exactly 60, which isn't above, so 9 fails. 63 (the count, not the hour), 60 (the threshold), 20 (the average) and 4 (the fourth row, counting from 1) fail too, as do "3 or 9" and "3 and 9".
