+++
key = "mtbf-and-mttr"
work_area = "answer"

[check]
type = "answer"
expected = "500"
match = "number"
hint = "add up the hours every scanner ran before you divide by the failures."
+++
# MTBF and MTTR

## Concept

Two **recovery metrics** describe how often something breaks and how quickly it's fixed:

- **MTBF** (mean time between failures) = total operating hours ÷ number of failures. For a group of devices, add up every device's hours first: 10 devices running 30 hours each is 300 operating hours, however the failures fall among them.
- **MTTR** (mean time to repair) = total repair time ÷ number of repairs. Three repairs taking 1, 2 and 6 hours give 9 ÷ 3 = 3 hours.

A higher MTBF means fewer failures; a lower MTTR means quicker fixes. Both feed recovery planning beside RTO and RPO: where nothing takes over, the MTTR must sit inside the RTO; where a standby takes over, it's how long you run without a spare. A low MTBF shows where spares or redundancy would pay.

## Example

A library's 25 self-checkout kiosks were in use for 120 hours each last month, and failed 5 times between them.

25 × 120 = 3,000 operating hours, and 3,000 ÷ 5 = an MTBF of **600** hours.

## Try it

The Geelong depot's 40 handheld scanners were in use for 50 hours each last month. Between them they failed 4 times.

What was the scanners' MTBF? Type a number of hours, then press **Check**. Press **Reset** to clear your answer.

## Hint

The operating hours are every scanner's hours together, not one scanner's.

## Check

The answer must be 500, as a number (500, 500 hours, 500h, five hundred): 40 × 50 = 2,000 operating hours, and 2,000 ÷ 4 failures = 500. 12.5 fails (one scanner's 50 hours ÷ 4: the hours must be the whole group's); 0.002 fails (the division swapped: failures ÷ hours); 2,000 fails (the hours, not yet divided); 10 fails (scanners ÷ failures); 8,000 fails (the hours multiplied by the failures).
