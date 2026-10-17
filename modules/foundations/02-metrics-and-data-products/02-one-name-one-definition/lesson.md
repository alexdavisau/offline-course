+++
key = "one-name-one-definition"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)((they|the\s+(two\s+)?counts?)\s+)?((differ|are\s+off|are\s+different)\s+)?(by\s+)?(1(\.0+)?|one)(\s+customers?)?'''
match = "regex"
hint = "work out each team's count first, then subtract the smaller from the bigger."
+++
# One name, one definition

## Concept

One name can hide two recipes, and both can be reasonable. "Active customer" might mean "ordered recently" to one team and "has an open account" to another.

The danger isn't that either recipe is wrong. It's two teams quoting **different numbers under the same name**, and nobody noticing until a meeting goes badly.

The fix is **one agreed definition per name**. Any other recipe gets a name of its own, such as "open accounts". (In Alation, an agreed business definition is a *glossary term*.)

## Example

At a gym, "active member" is:

- **200** on the 30-day recipe: visited in the last 30 days;
- **310** on the 90-day recipe: visited in the last 90 days.

Neither number is wrong. They're two different metrics, so they need two names, such as "active members (30 days)" and "active members (90 days)".

## Try it

A sample of five café customers:

| customer | days since last order | account open? |
|---|---|---|
| 1 | 12 | yes |
| 2 | 45 | yes |
| 3 | 100 | yes |
| 4 | 200 | yes |
| 5 | 30 | no |

- Sales says **active** means "ordered within the last 90 days".
- Finance says **active** means "has an open account".

By how many customers do the two "active" counts differ?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 1 (also accepted: one, 1 customer, by 1, they differ by 1): Sales counts customers 1, 2 and 5 (3); Finance counts customers 1 to 4 (4). 3 and 4 (one team's count), 0 and 7 fail.
