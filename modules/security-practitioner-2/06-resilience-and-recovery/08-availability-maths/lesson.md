+++
key = "availability-maths"
work_area = "answer"

[check]
type = "answer"
expected = "96.2"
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

Each cycle is MTBF hours working, then MTTR hours being repaired, so this is working time over the whole cycle. Multiply by 100 for a percentage. 1 − MTTR ÷ MTBF looks close, but it measures repair time against working time only, not the whole cycle.

Round only at the end. 0.98765 is 98.8% to one decimal place; rounding it to 0.99 first gives 99.0%, which is wrong.

Targets are often written as "nines": 99.9% is three nines. Each extra nine is much harder to reach, and the MTTR matters as much as the MTBF: halving repair time raises availability as much as halving how often it fails.

## Example

A local council's ticket machines have an MTBF of 190 hours and an MTTR of 10 hours.

190 ÷ (190 + 10) = 190 ÷ 200 = 0.95, an availability of **95.0%**.

## Try it

The Geelong depot's scanners have an MTBF of 500 hours, as you worked out, and a failed scanner is out of use for 20 hours on average while it's repaired.

What is their availability? Type it as a percentage to one decimal place (the % sign is optional), then press **Check**. Press **Reset** to clear your answer.

## Hint

Add the MTTR to the MTBF before you divide.

## Check

The answer must be 96.2, as a number (96.2, 96.2%, 96.20 and "about 96.2" all pass): 500 ÷ (500 + 20) = 500 ÷ 520 = 0.961538…, which is 96.2% to one decimal place. 96.0 and 96 fail (1 − 20 ÷ 500, the shortcut that leaves the repair time out of the cycle, or 0.96 rounded too early); 96.1 fails (cut off, not rounded); 96.15 and 96.1538 fail (not rounded to one decimal place); 0.962 and 0.96 fail (the fraction, not the percentage); 3.8 fails (the time down, 20 ÷ 520, as a percentage); 104.0 fails (520 ÷ 500, the division upside down).
