+++
key = "control-value"
work_area = "answer"

[check]
type = "answer"
expected = "10000"
match = "number"
hint = "spread the installation over the barrier's five years, add the yearly upkeep, and take that from the ALE it saves."
+++
# What a control is worth

## Concept

The ALE pays off when you weigh a control against its cost:

```
value a year = ALE before
             − ALE after
             − the yearly cost
```

ALE before minus ALE after is what the control saves each year.

The **yearly cost** is everything the control costs to run each year, plus any one-off price spread over the years it lasts: $9,000 for something that lasts 3 years is $3,000 a year.

A positive value means the control saves more than it costs. A negative one means it costs more than it saves: then accepting the risk, or transferring it (Security basics' **Four ways to treat a risk**), may be the better choice.

Keep the order: before, minus after, minus cost. Swapping before and after turns the saving into a loss.

## Example

A library's ALE for stolen laptops is $6,000 a year. Cable locks would cut it to $1,000. They cost $1,500 and last 3 years, and nothing to run.

Yearly cost = 1,500 ÷ 3 = $500. Value = 6,000 − 1,000 − 500 = **$4,500** a year.

## Try it

Sam has priced a flood barrier for the Geelong depot's comms room, from **The exposure factor**. It would cut the comms room's ALE from $30,000 to $12,000 a year. It costs $15,000 to install and lasts five years, and $5,000 a year to inspect and maintain.

What is the barrier's value a year? Type it in dollars, as a whole number (the $ sign is optional), then press **Check**. Press **Reset** to clear your answer.

## Hint

The yearly cost has two parts: the upkeep, and a share of the installation.

## Check

The answer must be 10000, as a number (10000, 10,000 and $10,000 a year all pass): the yearly cost is 15,000 ÷ 5 + 5,000 = 8,000, so the value is 30,000 − 12,000 − 8,000 = 10,000.

- 18000 fails: that's the saving alone. A control that costs nothing is rare, and this one costs $8,000 a year.
- 13000 fails: the installation left out (30,000 − 12,000 − 5,000).
- 15000 fails: the upkeep left out (30,000 − 12,000 − 3,000).
- -2000 fails: the whole $15,000 counted in one year, as well as the upkeep. It's spread over the five years it lasts.
- 3000 fails: the whole installation counted in one year, and the upkeep left out.
- -26000 fails: the ALE before taken from the ALE after (12,000 − 30,000 − 8,000), which turns the saving into a loss.
- -10000 fails: the cost minus the saving, the whole sum the wrong way round (8,000 − 18,000).
- 26000 fails: the cost added instead of taken away.
