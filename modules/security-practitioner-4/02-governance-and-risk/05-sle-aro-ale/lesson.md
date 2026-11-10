+++
key = "sle-aro-ale"
work_area = "answer"

[check]
type = "answer"
expected = "12000"
match = "number"
hint = "work out how many thefts there are in one year first, then multiply one theft's cost by that."
+++
# SLE, ARO and ALE

## Concept

Quantitative analysis puts a yearly dollar figure on a risk, from three measures:

- **Single loss expectancy** (**SLE**): what one event costs, in dollars. Where you know the cost of one event, that's the SLE. (The next lesson works it out from the asset's value.)
- **Annualised rate of occurrence** (**ARO**): how many times a year the event is expected. Three times a year is 3; once in 10 years is 0.1. From records, it's the count divided by the years they cover.
- **Annualised loss expectancy** (**ALE**): the loss expected in a year.

```
ALE = SLE × ARO
```

The ALE is a yearly average, not a forecast: a quiet year may cost nothing, a bad one several SLEs. Comparing ALEs shows which risks are worth spending on. The exam spells them "annualized".

## Example

A dental practice replaces its X-ray sensor whenever one is dropped, at $8,000 each time. That happens about once in 8 years.

SLE $8,000; ARO = 1 ÷ 8 = 0.125; ALE = 8,000 × 0.125 = **$1,000** a year.

## Try it

Ben's depot records show that 15 laptops were stolen from Larkspur's trucks over the last three years. Each theft costs $2,400: the laptop, a day's lost work, and the time to check what data was on it.

What is the ALE for laptop theft? Type it in dollars, as a whole number (the $ sign is optional), then press **Check**. Press **Reset** to clear your answer.

## Hint

The records cover three years, but the ARO is per year.

## Check

The answer must be 12000, as a number (12000, 12,000, $12,000 and "12000 dollars" all pass): 15 thefts ÷ 3 years = an ARO of 5, and 2,400 × 5 = 12,000.

- 2400 fails: that's the SLE, one theft's cost, not the loss in a year.
- 36000 fails: that's all three years' losses (2,400 × 15). The ALE is for one year.
- 7200 fails: multiplying by the 3 years instead of the ARO.
- 800 and 480 fail: dividing the SLE by the years or by the ARO, instead of finding the ARO first and multiplying.
- 160 fails: one theft's cost shared over the 15 thefts.
