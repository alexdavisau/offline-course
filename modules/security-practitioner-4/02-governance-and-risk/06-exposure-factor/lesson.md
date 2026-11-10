+++
key = "exposure-factor"
work_area = "answer"

[check]
type = "answer"
expected = "30000"
match = "number"
hint = "one flood costs the room's value times the share destroyed; then turn once in 5 years into a rate per year."
+++
# The exposure factor

## Concept

An event rarely destroys everything. The **exposure factor** (**EF**) is the share of the asset's value that one event destroys, from 0% to 100%:

```
SLE = asset value × EF
```

Where you know the damage in dollars, the EF is the damage divided by the value: $45,000 of damage to a $180,000 asset is 25%. The exam's list doesn't name the EF, but SLE questions use it.

The asset's value is what it's worth to the organisation: the equipment, the data, and the work to rebuild them, not only its price.

Then, as in **SLE, ARO and ALE**, the ALE is the SLE times the ARO. For an event once in 10 years, the ARO is 1 ÷ 10 = 0.1. Multiplying by 10 instead would give ten events a year, a hundred times too many.

## Example

A sports club's clubhouse is worth $400,000. An assessor says a grass fire reaching it would do about $100,000 of damage, and one is expected about once in 20 years.

EF = 100,000 ÷ 400,000 = 25%, so the SLE is $100,000. ARO = 1 ÷ 20 = 0.05. ALE = 100,000 × 0.05 = **$5,000** a year.

## Try it

The Geelong depot's comms room, with its dock server, its switches, their data and the work to rebuild them, is worth $500,000 to Larkspur. Sam estimates a flood through it would destroy 30% of that value. Floods from the creek behind the depot reach the comms room about once in 5 years.

What is the comms room's ALE for flooding? Type it in dollars, as a whole number (the $ sign is optional), then press **Check**. Press **Reset** to clear your answer.

## Hint

Once in 5 years is less than once a year, so the ALE is smaller than one flood's cost.

## Check

The answer must be 30000, as a number (30000, 30,000 and $30,000 all pass): SLE = 500,000 × 30% = 150,000; ARO = 1 ÷ 5 = 0.2; ALE = 150,000 × 0.2 = 30,000.

- 150000 fails: that's the SLE, one flood's cost, not the loss in a year.
- 750000 fails: multiplying by 5 instead of the ARO of 0.2, as if five floods came every year.
- 100000 fails: the exposure factor left out (500,000 × 0.2), as if a flood destroyed the whole room.
- 2500000 fails: the exposure factor left out and multiplied by 5.
- 45000 fails: the 30% used again where the ARO belongs (150,000 × 0.3).
- 30 fails: that's the exposure factor, not the ALE.
