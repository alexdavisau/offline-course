+++
key = "availability-maths"
work_area = "answer"

[check]
type = "answer"
expected = "99.0"
match = "number"
hint = "divide the MTBF by the MTBF and MTTR added together, multiply by 100, and round only at the end."
+++
# Availability maths

## Concept

**Availability** is the share of time a system is working. It comes from the last lesson's two measures:

```
availability =
  MTBF ÷ (MTBF + MTTR)
```

Each cycle is MTBF hours working, then MTTR hours being repaired, so this is working time over the whole cycle. Multiply by 100 for a percentage.

Round only at the end. 0.98765 is 98.8% to one decimal place; rounding it to 0.99 first gives 99.0%, which is wrong.

Targets are often written as "nines": 99.9% is three nines. Each extra nine is much harder to reach, and the MTTR matters as much as the MTBF: halving repair time raises availability as much as halving how often it fails.

## Example

A local council's ticket machines have an MTBF of 190 hours and an MTTR of 10 hours.

190 ÷ (190 + 10) = 190 ÷ 200 = 0.95, an availability of **95.0%**.

## Try it

The Geelong depot's scanners have an MTBF of 500 hours, as you worked out, and a failed scanner takes 5 hours on average to repair.

What is their availability? Type it as a percentage to one decimal place (the % sign is optional), then press **Check**. Press **Reset** to clear your answer.

## Hint

Add the MTTR to the MTBF before you divide.

## Check

The answer must be 99.0, as a number (99.0, 99.0%, 99.00 and 99, which is the same number, all pass): 500 ÷ (500 + 5) = 500 ÷ 505 = 0.990099…, which is 99.0% to one decimal place. 99.01 and 99.0099 fail (not rounded to one decimal place); 0.99 and 0.990 fail (the fraction, not the percentage); 1.0 fails (the time down, 5 ÷ 505, as a percentage); 101.0 fails (505 ÷ 500, the division upside down); 99.1 and 99.5 fail.
